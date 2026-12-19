# `AUTH` — the engine's transport-authentication unit — behaviour contract (typed §13 register + consumer appendix)

- **Unit:** **`AUTH`** — the **transport-authentication unit**: the `gnosis-server` boot generates a **per-boot
  secret** (`32` CSPRNG bytes), hands it to the consumer as **one line on the stdout pipe the consumer opened,
  BEFORE the bind**, and enforces it through **ONE outermost per-request layer wrapping the whole `router()`** —
  covering **every** route with **only `/engine/status` exempt**. It is the **third unit of the `GR-8`/shell-auth
  flow** and is **independent of `A1`/`A2`** (`gr8-enrich-and-shell-auth-review.md` **§Order: "AUTH is
  independent"**), with the one ordering caveat that record states: if it lands first, `A2`'s red set is derived
  against an **auth-aware** router and `R-L9`'s spawns must read the token.
- **Spec (canonical, cited by clause and never edited):** `docs/specs/gnosis.md` **§4.1.4**/§11 (the fail-state
  catalogue — **untouched by this unit**), **§4.6.1** (the status surface), and the transport posture the canonical
  contract leaves to the consumer (`gnosis.md:898-903`: the engine holds no user-facing credentials).
- **Authority (each read this pass):** the gate-1 record `docs/specs/gr8-enrich-and-shell-auth-review.md` — its
  **`## AUTH — the per-boot secret`** section (**:18-26**), its **verdicts row for `AUTH`** (**:41**: *"ACCEPTED-WITH-CONDITIONS |
  the per-request outermost layer covering both SSE paths; the `401` transport code; the fail-closed rule verbatim;
  the closure witness left unamended by construction; **R-A accepted by the user**"*), **POST-RECORD UPDATE 1**'s
  **R-A row** (**:53**: *"ACCEPT the spawn-channel hand-off, with the exposure DOCUMENTED … a launcher that
  redirects the child's stdout to a world-readable file leaks the token — an operator-visible leak invisible to
  the test suite, accepted rather than engineered around (the `0600`-file alternative, which would owe the
  sixth-configuration-read amendment, is **refused as the costlier remedy**)"*), the **STAGE 4 change-analysis**
  (**:60 ff.**, its `AUTH` row *"PROCEED-WITH-AMENDMENTS"*, and **corrections 6/7/8/9**), and the **risk register's
  R6/R7** (**:99**). Secondary authorities this pass read in full: `docs/specs/a2-override-routes-spec.md`
  **§1/§9.2 (vii)/§9.3/§13.1 `P-IM-38`/`P-IM-43`/§15** (the two-state 401-vs-404 conditioning `AUTH`'s landing
  creates), `docs/specs/p2-gnosis-server.md` **§5.5** (the transport-code table + the disjointness clause),
  **§7.2 (NEW-2)**, **§9.5.1 `P-TP-3`**, **§9.5.4's `P-TP-6` note** and the witness it names,
  `docs/specs/p2-gnosis-server-live-pending-battery.md` **§3.6**, `docs/specs/u4-cursor-paged-reads.md`
  **§3.9/§6.1** (the *other* transport code's precedent), `docs/specs/durable-store-spec.md` **§5.4.A item 9 /
  R-2 / §6.4**, and `docs/specs/engine-wire-contract.md` **§7.1/§14.3/§14.4** (the appendix precedent).
- **Gate history (AUTH-R2-7; AUTH-R3-6 corrects the file name):** this unit's spec-gate rounds are **filed in the tree**
  and are the loop's discoverable record, in **ONE** file — `archive/reviews/2026-09-22-auth-spec-gate-rounds1-2.md` —
  whose **round 1** section (**:7**) records **25 findings: 7 MUST-FIX / 11 SHOULD-FIX / 7 NOTE** (landed in one
  remand pass, §16's own table) and whose **round 2** section (**:41**) records **7 findings: 1 MUST-FIX / 3
  SHOULD-FIX / 3 NOTE** (the `AUTH-R2-1`…`AUTH-R2-7` of **§16.1**, landed in the single pass recorded there); **round
  3** is recorded in **§16.2** of this file, **round 4** in **§16.3** (**9 findings: 2 MUST-FIX / 4 SHOULD-FIX /
  3 NOTE**, the `AUTH-R4-1`…`AUTH-R4-9` of `AUTH-R4 — round 4 (the seam pass)` below — whose two MUST-FIX are the
  **trigger-1 re-home + the five-move ordering** and the **seam's exact Rust spellings**, both **adjudicated and
  implemented as ruled**). **Superseded round-1 text is kept verbatim in this file with its dated
  marker, so a reader can compare the record with the contract without leaving either.** *(Pre-remand this loop's
  history was **unreproducible from the tree** — the round-1 report existed only in the round's report text; the filed
  file **is** the fix. The intermediate pointer `…-auth-spec-gate-round2.md` named a file that does not exist and is
  superseded — AUTH-R3-6.)*
- **Green stage (the pass's reading — `AUTH GREEN-STAGE FIX, 2026-09-22`, findings `A-9`/`A-16`):** the landed readings
  the supervisor's green-stage record carries (`archive/reviews/2026-09-22-auth-*.md`; its **greens carrier is gate
  5's**), printed here so a third party can check the eventual **DONE** row against this contract — **red: `8` compile
  errors / `0` assert-red** (the red set's compile-red half: the lib seam does not exist, so the landed new targets
  cannot compile; **no** assertion-level red); **the conformance target `8/8`**; **`props_auth` `8/8` with the
  register's `7` rows HELD** (`7` rows + the 9th budget witness = `8` ✔, §13.1/§13.5); **the suite `1077 passed /
  0 failed / 1 ignored` on `55` targets** (the `55` reproduces: `53` landed + the **two** new targets that exist at the
  green pass = `53 + 2` ✔, §12 item 6); **`clippy` `0`** and **`fmt` `0`**. ***(AUTH GREEN-STAGE FIX, 2026-09-22 —
  GATE-5 BLIND-SET FIX, `RED-3`: the conformance target's path in this bullet is the **SUPERSEDED SPELLING** and is
  kept verbatim as this bullet's dated record; **in force it is `tests/auth_transport_conformance.rs`**, the landed name
  `Cargo.toml`'s own `AUTH` block carries — the two-target count and every figure above are unmoved (§6.2 rows 1/15,
  §15's *new test targets* row; `autg35`).***)*** **These are this pass's reading, not
  contract claims** (§0's DOC-LAYER-ONLY rule): this file pins the **obligations** and the figures that reproduce from
  its own terms, while **§16.5** records the four spec-side corrections landed with them (`A-17`'s `P-IM-47`
  re-pricing and the executed Σ's re-derivation, `A-16`'s target reconcile, `A-15`'s coverage gap, `A-9`'s
  green-stage pointer) and the figures of the reading this file could **not** decompose (§16.5's gaps).
- **Green-stage corpora-widening reconcile (AUTH GREEN-STAGE RECONCILE, 2026-09-22 — recorded at §16.6):** the
  **executed terms in force are `49, 35, 8, 12, 44, 26, 13`, `Σ = 187 ≤ Σ caps = 350 ≤ 400`**, with **every case `≤` its
  own cap** (the tightest: `P-IM-45` `35 ≤ 40` and `P-IM-48` `44 ≤ 45`), the cap vector `[50, 40, 45, 75, 45, 40, 55]`
  **unmoved**, max `75 ≤ 100`, and `P-IM-47` reading **`12`** — its `64` charset checks as sub-checks inside ONE charset
  case, with its **frame-injectivity corpus** as the tenth case. ***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 —
  the clause above is the landing-time record and is kept as it. In force, with the unit's `POST /engine/maintenance`
  row in the non-exempt partition (`NON_EXEMPT_ROWS` `20 ⇒ 21`), the two matrix rows gain **two** cases each: the
  executed terms read **`51, 35, 8, 12, 46, 26, 13`, `Σ = 191 ≤ Σ caps = 352 ≤ 400`**, the cap vector in force is
  **`[51, 40, 45, 75, 46, 40, 55]`** (`P-IM-44` `50 ⇒ 51`, `P-IM-48` `45 ⇒ 46` — the two caps those rows' counts are
  measured against), and the tightest case-to-cap pairings are **`P-IM-45` `35 ≤ 40`** and **`P-IM-44` `51 ≤ 51`**
  (zero cases of slack — that row's cap is priced by the same `21 × 2` matrix its terms carry, as §13.1 note 2's
  AUTH-R2-6 clause states; the superseded `49 ≤ 50` / `44 ≤ 45` pairings of this landing-time record are dated
  records). The superseded
  `187`/`350` pair and the superseded vector above are dated records; max `75 ≤ 100` and every case `≤` its own cap
  hold unmoved.***)*** ***(`C3 CAP AMENDMENT, 2026-12-19 — the commit-batched-writes unit's `POST /batch` adds one
  non-exempt row (`NON_EXEMPT_ROWS` `32 ⇒ 33`, after ER-01 E1's two fact reads, ER-01W W1's fact write and ER-02's
  two lifecycle rows), so the two matrix rows — which walk **every** non-exempt row — each gain **two** cases. In
  force the executed terms are **`75, 35, 8, 12, 70, 26, 13`, `Σ = 239`**, the cap vector **`[75, 40, 45, 75, 70,
  40, 55]`, `Σ caps = 400 ≤ 400`**, and the tightest pairings **`P-IM-44` `75 ≤ 75`** and **`P-IM-48` `70 ≤ 70`**
  (zero slack, priced by the same `33 × 2` matrix). The superseded `51`/`70`/`191`/`352` readings above stay as
  their dated records; `tests/props_auth.rs`'s `pinned_caps` / `AUTH_EXECUTED_TOTAL` / `AUTH_CAP_TOTAL` are the
  in-force instrument. This marker moves no route, no wire code and no §11 row.***)*** **The superseded readings are kept as dated records
  and are NOT in force:** the round-4 terms `43, 23, 8, 74, 43, 24, 12` (`Σ = 227`), `A-17`'s `P-IM-47` = `11` with
  `Σ = 164`, and the sibling targets' `250` window (`[49, 35, 8, 75, 44, 26, 13]`, which counted the `64` charset
  positions as cases). **Every printed term equals the runtime count the sibling `#[test]`s accumulate** — see §16.6,
  which is the one home of this pass's figures and of its gaps. **These are contract figures, not a green reading**
  (§0's DOC-LAYER-ONLY rule).
- **Date:** 2026-09-22. **Role:** SpecWriter (`spec_writer`).
- **Status: THE SPEC PHASE IS AUTHORIZED; THE CODE IS NOT.** Every gate-1 condition on `AUTH` is satisfied (the
  mechanism, the enforcement point, the transport `401`, the fail-closed rule, the hermeticity plan; **R-A was
  accepted by the user with the exposure documented** — `:41`/`:53`/`:56`). **This file authorizes no code, writes
  no `src/`, no `tests/`, no `Cargo.toml` and no tracker.** `AUTH`'s code was **not** already authorized, so the
  remainder of the sequence is the repo's own: **this spec's reviewer loop must return EMPTY**, and then the
  **user's go-ahead for this unit's code** is sought at the unit boundary (`AGENTS.md`'s spec-gate + autonomy
  rules). Only then does the TestWriter derive the red set from this file alone. ***(AUTH GREEN-STAGE FIX, 2026-09-22 —
  `A-9`: this bullet is the **SPEC-TIME** status and is kept verbatim; the unit has since been authorized and stands at
  its **GREEN** stage — the figures and their label are in the green-stage bullet above, and the pass's record is the
  supervisor's `archive/reviews/2026-09-22-auth-*.md` (greens carrier: gate 5). The bullet's *"this file authorizes no
  code"* half is a statement about **this file**, and it still holds.***)***
- **What this file itself edits:** **nothing outside itself.** It is a new file, so it carries **no dated in-place
  markers** — the dated markers it does carry are **internal** (its own ROUND 1/ROUND 2/ROUND 3 records, §16/§16.1/§16.2,
  **plus round 4's §16.3, round 5's §16.4 and the green-stage pass's §16.5**);
  every existing file it obliges is named in **§6** with the edit it owes, and **none of them is edited by this pass**.
- **Layer (RCA-12): DOC-LAYER ONLY.** Every claim here is a **contract** claim. **No green at any layer proves the
  engine authenticates anything**: the hand-off line, the layer's placement, the `401` bytes, the constant-time
  comparison and the fail-closed refusal are *claims*, realized only by the red set (§12) → green → the property
  layer (§13) → the blind set → the live row (**`R-L10`**, §9).
- **How to read this file:** §0 the unit in one paragraph · §1 what it owns and does **not** own · §2 what was
  measured (the tree ground truth) · §3 the hand-off mechanism · §4 the per-request layer · §5 the unauthenticated
  outcome + the transport code (§5.3 the counting criterion) · §6 the same-unit edit list · §7 the secret's
  lifecycle (§7.5 the two-generations instrument) · §8 the fail-closed rule (three triggers) · §9 the live row
  `R-L10` + the `SIX ⇒ SEVEN` obligation · §10 the consumer appendix (6 clauses) · §11
  tracker/record obligations · §12 red-set readiness · §13 the **typed register** + execution plan + budget witness
  (note 2 = the executed-count convention) · §14 residuals (13) · §15 census + cross-references · **§16 this file's own
  pass records (§16 round 1's 25 findings; §16.1 round 2's 7, `AUTH-R2-1`…`R2-7`; §16.2 round 3's 10,
  `AUTH-R3-1`…`R3-10`, with the one-home/one-reading table and the re-derived figures; **§16.3 round 4's 9,
  `AUTH-R4-1`…`R4-9` — the seam's pinned Rust spellings, the five-move order and its instrument**; **§16.4 round 5's
  9, `AUTH-R5-1`…`R5-9`, with the ordinal sweep and the hygiene sweeps**; and **§16.5 the green-stage spec pass's four
  records — `A-17`'s `P-IM-47` re-pricing and the executed Σ's re-derivation, `A-16`, `A-15`, `A-9`**; and **§16.6 the
  corpora-widening reconcile — the seven executed terms re-priced to the sibling targets' runtime counts
  (`49, 35, 8, 12, 44, 26, 13`, `Σ = 187`) with their dated records and its own gaps**)**.

---

## 0. What this unit is, in one paragraph

Today the engine has **no authentication at all**: the loopback port accepts any request from any process, `caller`
is a **decode-layer field** that is validated for presence and then **dropped** (`dispatch` never passes it to the
store — `src/bin/gnosis_server.rs:133`'s own doc comment, *"engine-side RBAC enforcement is a PACKAGE item, so the
engine methods are called without a `caller` param"*), and the accepted residue is recorded in
`GNOSIS-RBAC-EDIT-ENFORCEMENT` (*"the engine's mutating methods are callable by any process that can reach the
loopback port directly"*). The user's ruling of 2026-09-22 moves the boundary: the engine **DOES** become an
authenticating party, with a per-boot secret it **generates** and **hands to the consumer**, so the C5 record's
*"authorization gate → SHELL"* becomes ***"transport authentication → ENGINE; policy authorization stays SHELL"***.

***(AUTH REMAND ROUND 1, 2026-09-22 — N-5: the C5 row is **NOT superseded**. In force
`GNOSIS-RBAC-EDIT-ENFORCEMENT` (`docs/decisions.md:126`) is **amended as to the transport/residual half only**:
its authorization-gate ruling (*"the RBAC edit-authority enforcement lives in the SHELL, not the engine"*, the
engine holds no authority mapping, the shell's deny is the enforcement) is **unchanged and re-affirmed**; what moves
is its **residual-risk sentence** about the loopback port, narrowed by this unit. The pre-remand wording
*"superseding `GNOSIS-RBAC-EDIT-ENFORCEMENT`"* (which this file carried in §6.3 cell 6 and §11 row 1) is
**superseded**; the new ACTIVE row `GNOSIS-ENGINE-TRANSPORT-AUTH` **adds** a boundary half, it does not retire the
old row's ruling.***)***
`AUTH` is that contract: a `32`-byte CSPRNG token, **one line on the spawned process's stdout, written and flushed
before the loopback bind**, enforced by **one outermost per-request layer wrapping the whole router** — every route,
both SSE paths and both paged reads included, **only `/engine/status` exempt** — answering an unauthenticated
request with a transport **`401` + `{"code":"unauthenticated","message":…}`** (the §5.5 body shape, **no §11 row**,
**no new `StoreError` variant**, **no new `DecodeError` variant**), refusing to serve at all when a declared secret
cannot be resolved or handed over, and adding **no configuration read** (the bin's closed set stays **FIVE**;
**`P-TP-6`'s witness needs no edit** — measured, `props_gnosis_server.rs:11027-11056`). It adds **one** live row
(**`R-L10`**, the battery's count moving **`SIX ⇒ SEVEN`**) and **one** new test-visible lib **seam** (**6** items,
pinned by name **and by exact Rust spelling** at §13.1 `P-IM-48`; **AUTH-R4-2** — the canonical item numbering is
pinned at the **SEAM-ITEM NUMBERS** marker after the round-2 marker below), and it
leaves `route_bijection()`'s **21** rows *(**`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — **`22` in force** (`src/server.rs:86-126`, the unit's operator-only `POST /engine/maintenance` appended); the `21` is the AUTH-landing-time record and the claim it supports — this file adds no route — is unmoved)*, the `ENGINE_ENDPOINTS` **11**, the §11 map **22**, `code_table()` **22**
and the `StoreError` enum **22** absolutely unmoved.

***(AUTH REMAND ROUND 1, 2026-09-22 — F-4 seam [**dated record: the bare-`Router` spelling below is SUPERSEDED by the
round-2 marker that follows, and the `five` item count by the round-3/round-4 markers**]: the "test-visible
constructor" is in force ONE wrapper entry point, `pub fn wrap_with_transport_auth(app: axum::Router, token: AuthToken) -> axum::Router`, and the lib does
**not** — and cannot — assemble the bin's route set (the bin's handlers are `[[bin]]`-private). The bin is its
**one** production caller, at step **14b**; the "one outermost layer over every route" property therefore holds
**by construction for the bin** and is licensed by a **source-text sweep over the bin** (§13.1 `P-IM-44`), while
the lib-level ON/OFF matrices and `P-SM-12`'s seeding quantify over a **test-owned router** the test builds from
the lib-visible `route_bijection()` plus stub handlers (§4.4). The seam's exact items are §13.1 `P-IM-48`'s — **six**
of them, **named and Rust-spelled there and in §4.4's code block** (AUTH-R4-2), with the canonical item numbering
printed at the SEAM-ITEM NUMBERS marker below and repeated in §6.1/§15; the `five` this sentence printed before round
3 (and the `of them, per the marker that follows.` clause that carried it) is that round-2-time record.)***

***(AUTH REMAND ROUND 2, 2026-09-22 — AUTH-R2-1/AUTH-R2-3: two corrections to the sentence above. (a) The seam is
**FIVE** items, not one: `AuthToken`, the generator, the hand-over helper, the comparator and the wrapper
(§13.1 `P-IM-48`; **superseded by round 3 — AUTH-R3-2 — where the seam reads SIX with the fallible constructor added
as item (6); the `FIVE` here is the round-2-time record, kept per this file's discipline**). (b) The wrapper is **FALLIBLE** — in force `pub fn wrap_with_transport_auth(app: axum::Router,
token: AuthToken) -> Result<axum::Router, TransportAuthError>`, with the lib-visible error enum
`pub enum TransportAuthError { UnusableToken }` (§4.4). The bare-`Router` return the round-1 seam pinned had **no
error channel**, which made `P-IM-48`'s trigger-1 refusal and its unusable-token arm underivable — a TestWriter would
have had to **invent** the error type. The pre-remand bare-`Router` spelling is kept as the dated record at §4.4.***)***

***(SEAM-ITEM NUMBERS — PINNED ONCE (AUTH-R4-4, and read wherever an ordinal appears): the seam's items are
numbered **by number AND by name**, and the numbering is **(1)** `AuthToken` · **(2)** `try_from_declared_bytes` ·
**(3)** `generate_declared_secret` · **(4)** `write_secret_line` · **(5)** the comparator · **(6)
`wrap_with_transport_auth`**, with the error type `TransportAuthError` **not** an item (it is the **signature half of
items (2), (3) and (6)**). §13.1 `P-IM-48`, §6.1 row 1's "the six, counted" clause, §15's seam row and §16.2's
one-home table all print **this** numbering; the round-2-time spelling that numbered the wrapper **(5)** and the
constructor **(6)** is **superseded** (it made "item (6)" denote two different items in two cells), and §6.1's
error-type clause names the **constructor** and the **wrapper** in words rather than by "items 5/6".)***

***(AUTH REMAND ROUND 1, 2026-09-22 — F-1 census: the live `router()` carries **18** `.route(` calls (measured),
not **14**; **14** was the **pre-`A2`** count and is kept only where printed as such. 18 calls ⇒ the 21
`(verb, path)` rows: **8** CRUD-registrations ⇒ **11** CRUD rows, **3** U4, **4** `A2`. Corrected at §1, §2.1,
§2.2 and §15. `A2`'s own spec/record keep their `14` as theirs — this file's `18` is this file's to state.)***

---

## 1. What this unit owns — and, in terms, what it does NOT

| # | `AUTH` OWNS | pinned at |
| --- | --- | --- |
| 1 | the **mechanism** — 32 CSPRNG bytes, generated per boot, handed over as **one stdout line before the bind**, with the two priced alternatives refused | §3, §7 |
| 2 | the **enforcement point** — **one** outermost per-request layer wrapping the whole `router()`, covering every route, with `/engine/status` the only exemption | §4, §9 |
| 3 | the **unauthenticated outcome** — transport `401` + the §5.5 body shape + the code `unauthenticated`, as the **sixth member of the §5.5 closed family** and the **seventh** transport code in the tree | §5 |
| 4 | the **fail-closed rule** — declared-but-unresolvable or an uncompleted hand-over ⇒ **refuse to serve**: non-zero exit **before** the bind, **no listener**, **one** stderr line, and the per-request equivalent. **The drivable trigger-1 refusal is the constructor's** `Err` (`try_from_declared_bytes` on an empty / not-`32` slice); the **wrapper's** `Err` return is a **DEFENSIVE GUARD** — retained, and **unreachable by construction** on every landed path (§8.1) | §8 |
| 5 | the **secret's lifecycle** — the seam's token item, its encoding, its one-line frame, the never-logged / never-echoed / never-written-to-a-file rules, per-boot regeneration, process-memory-only residence | §7 |
| 6 | the **comparison** — **constant-time over the full token**, with the instrument that makes it falsifiable stated (a source-text probe; **no timing test**) | §4.3 |
| 7 | the **hermeticity plan** — auth-OFF default, no new configuration read, `P-TP-6`'s witness unamended, and the **test-visible router WRAP seam** for the on path (one **fallible** wrapper entry point over an already-built `axum::Router`, with its lib-visible error type, **plus** the fallible lib-visible `AuthToken` constructor the trigger-1 input is built through — **plus** the generator and the hand-over helper, both **named and Rust-spelled** at §4.4/§13.1 `P-IM-48`; the seam is **6** items, §4.4/§13.1 `P-IM-48`; the test owns the router, §4.4) | §4.4 |
| 8 | the **same-unit edit list** (**`src/` = 6 cells** (5 edits + 1 non-change pin: **1** new module + **1** lib re-export cell + **1** bin cell (the step-14b block) + **1** doc-comment set + **1** manifest line + **1** non-change pin — §15's `src/`-cell row is the one home of this number, and **§6.2's pinned pointer prints the same six file-cells verbatim**, AUTH-R3-7), **14** `tests/` edit-targets, 3 new targets, **10** `docs/` cells) | §6 |
| 9 | the live row **`R-L10`** + §3.6's row count **`SIX ⇒ SEVEN`** | §9 |
| 10 | the **consumer appendix** — 6 clauses, owed at `engine-wire-contract.md` **§14.5** | §10 |
| 11 | the **typed §13 register** (7 rows) + the execution plan + the **9th** budget-discipline witness | §13 |
| 12 | the **tracker/record obligations** (§11 — landed by the supervisor, not by this file) | §11 |

**What `AUTH` does NOT own, in terms (so no reader has to infer it):**

- **No §11 row, no `StoreError` variant, no wire code.** The §11 map stays **22** rows, the enum **22** variants,
  `code_table()` **22** rows, `wire_code()` unchanged, `server_status` unchanged. **The §11 23rd-row alternative is
  REJECTED** — the gate record's ruling (`:22`), because it would drag `code_table()`, `wire_code()`,
  `server_status`, `from_wire`, the goldens, the 22-total test and the enumerators.
- **No new `DecodeError` variant, and therefore no change to the decode domain.** `unauthenticated` is **not** a
  request-decode outcome: the layer runs **before** any handler, so no envelope is ever parsed on an unauthenticated
  request. `request_decode_code` (`src/wire/query.rs:339`) and `request_decode_status` (`src/server.rs:56`) keep
  their **five**-variant domain, and §5.5's *"total over the same domain"* clause is **unmoved**.
- **No new route and no change to the route table.** `route_bijection()` keeps **21** rows *(**`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — **`22` in force** (`src/server.rs:86-126`); what this bullet claims about THIS file is unchanged — `AUTH` adds no route and no row)*
  (`src/server.rs:86-118` *→ **`:86-126`***), `ENGINE_ENDPOINTS` **11**, the live `router()` **18** `.route()` calls *(**→ 19***) mapping to **21** *(→ **22**)*
  `(verb, path)` rows (`src/bin/gnosis_server.rs:950-981`; the pre-`A2` count was **14**, now a dated record, §2.7).
  The layer is **not** a route, and it appears in **no** enumeration.
- **No new configuration read.** The bin's closed read set stays **FIVE** (§2.3), so the `0600`-file alternative's
  *"sixth configuration read"* is never owed and **`P-TP-6`'s closure witness is unamended**.
- **No dependency, except one disclosed manifest line.** `getrandom = "0.2"` (§7.1) — a line plus a
  transitive-only crate becoming addressable; **no new source and no version move** is added to the graph.
- **No `[[bin]]`-only obligation.** Every falsifiable half of the contract is reachable from a `cargo test` target
  through the new lib **wrap seam** (§4.4) or is a spawn-observable candidate of `R-L10` (§9). The one half that is **not**
  reachable is the **spawned** bin's own `401` (the bin always enforces; the wrapped **test-owned** router is the
  on-path instrument) — disclosed as a residual (§14 item 2), not papered over.
- **No policy, no identity, no ranks.** The token proves **possession**, not identity; the engine still holds no
  authority mapping, compares no rank, and refuses nothing for a low authority. `InsufficientAuthority` stays
  **RESERVED**. The `caller` decode-layer presence check and the shell's deny are **untouched**.
- **No canonical-spec edit.** `docs/specs/gnosis.md` is cited, never edited; the RBAC/authentication reconcile is an
  **upstream ask** on `docs/HANDOFF.md` (§11).

---

## 2. What was measured this pass (the tree ground truth, so the contract is anchored)

**Instrument:** reads of `src/bin/gnosis_server.rs`, `src/server.rs`, `src/lib.rs`, `src/wire/query.rs`,
`src/wire/status.rs`, `src/store/mod.rs`, `Cargo.toml`, `Cargo.lock`, and the two witness cells in `tests/`; plus
line-level sweeps of `tests/` for the transport-code arrays, the spawn helpers and the route-table consumers. Every
`file:line` below is a **convenience**; the **clause name** is the anchor (this repo's standing rule).

### 2.1 The boot order (`src/bin/gnosis_server.rs::main`, doc-comment at `:1095`)

| # | step | landed anchor | what it does |
| --- | --- | --- | --- |
| 1 | `parse_port()` | `:57-67` (`std::env::args()` at `:58`) | the `--port` read (config read **1**) |
| 2 | `OllamaProvider::from_env()` | `:1012-1021` (`var` at `:1013`/`:1014`) | the provider probe's inputs (reads **2**/**3**) |
| 3 | `store_config(identity)` | `:1083-1093` (`var` at `:1084`) via `provider_request_timeout()` (`:1028-1031`, `var` at `:1029`) | the store config + the knob (reads **4**/**5**) |
| 4 | `open_store(&config)` | `:1105-1111` | **the recover-or-refuse path: `Err` ⇒ one stderr line + `exit(1)` at `:1108`/`:1109`, before the bind** — the `R-L6`/`open_store` precedent the fail-closed rule mirrors |
| 5 | the provider probe | `:1122-1133` | `BootProvider::{Absent, Unreachable, Reachable}` |
| 6 | the derived-cache load + composition | `:1163-1165` (`load_derived_artifacts`, `compose_boot_indexes`) | the §2.12 load-or-rebuild step |
| 7 | the build-failure diagnostic | `:1171-1173` | one stderr line, **before** the composition that consumes `built` |
| 8 | the derived-cache mismatch diagnostic | `:1181-1185` | one stderr line |
| 9 | the snapshot composition | `:1191-1195` | `epoch` bound to `store.epoch()` |
| 10 | `boot_wiring` | `:1201-1208` | the returned flag vector is **discarded** (derived, never applied) |
| 11 | `store.swap_snapshot(snapshot)` | `:1209` | the boot's **single** install site |
| 12 | `store.persist_boot_derived_cache()` | `:1218` | best-effort |
| 13 | `set_embedding_provider` (only in `Reachable`) + `set_engine_state` | `:1219-1222` | the wiring |
| 14 | `let app = router(store);` | **`:1223`** | the router is assembled here |
| 15 | `TcpListener::bind("127.0.0.1:{port}")` | **`:1225-1227`** | **the bind** (`.expect(...)` — a port conflict panics *after* the hand-over) |
| 16 | `axum::serve(listener, app)` | `:1228` | serves |

**`fn router(store: Arc<Store>) -> Router`** is `src/bin/gnosis_server.rs:950-981`. It declares **18** `.route()`
calls mapping to the **21** `(verb, path)` rows of the table *(→ **22**)* (§2.2). **It takes no token and knows nothing of auth
today.**

***(AUTH REMAND ROUND 1, 2026-09-22 — F-1 census: `14` was the **pre-`A2`** count and is kept here as that dated
record only. Measured in force: `18` `.route(` call sites, i.e. `14` pre-`A2` + `A2`'s `4` appended rows; `A2`'s
last four calls (`:973`–`:979`) are the four `POST /graph/…` rows. An ordered count of the call sites: `:952`
`/rag/query` · `:953` `/rag/stream` · `:954` `/engine/status` · `:955` `/documents` (2 verbs) · `:956`
`/documents/:id` (2 verbs) · `:957`–`:960` the four `/documents/:id/<verb>` rows · `:961` `/wikis` (2 verbs) ·
`:962` `/wikis/:id` · `:964` `/changes` · `:965` `/wikis/:id/nodes` · `:966` `/wikis/:id/edges` · `:973`–`:979`
the four `A2` rows = `3 + 2 + 4 + 1 + 1 + 3 + 4 = 18` ✔, and the rows those calls carry are
`3 + (2+2+4) + (2+1) + 3 + 4 = 3 + 8 + 3 + 3 + 4 = 21` ✔ — the eight CRUD-registrations give **11** CRUD rows
(three paths carry two verbs each: `/documents`, `/documents/:id`, `/wikis`).)***

**The two placements this unit pins (and that a TestWriter can derive):** the **hand-over line** is written at the
step between the last state mutation (`:1222`) and the bind (`:1225`) — i.e. **after `router(store)` is assembled and
before `TcpListener::bind`**, at the step the contract calls **step 14b** (§3.3); and the **layer** wraps the whole
router at the same step, so `axum::serve` receives a router that is already covered (**there is no second home for
either**, and the layer's placement is *outside* every `.route()` call by construction — a route cannot be
registered "without auth" because auth is not registered per route).

### 2.2 The route surface (21 rows *(**`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — **`22`** in force**)* — unmoved by this unit)

***(`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — **THIS SUBSECTION'S LIVE FIGURES ARE SUPERSEDED IN FACT AND ARE KEPT VERBATIM AS THE `AUTH`-LANDING-TIME RECORD; the subsection's own claim — the route surface is UNMOVED BY `AUTH`, which adds no route and no row — is unmoved and is re-affirmed.*** The superseded figures, element-wise, each with its in-force reading: the surface **`21` rows** → **`22`** (`src/server.rs:86-126`, the unit's operator-only `POST /engine/maintenance` appended as row 22); the live `router()`'s **`18`** `.route()` calls → **`19`** (`src/bin/gnosis_server.rs:1042-1081`); the partition's **`20 + 1 = 21`** → **`21 + 1 = 22`** rows with the **non-exempt** set reading **`21`**; the class arithmetic `3 + (2+2+4) + (2+1) + 3 + 4 = 21` → `3 + (2+2+4) + (2+1) + 3 + 4 + 1 = 22`; and the per-row outcome list of **`21` entries** → **`22`** (the new row's `POST`-only registration makes its wrong-verb probe `405`). **No `autg` id, criterion, cap or verdict of this file is re-scored by this marker**, and the register's own terms are already amended by the CAP AMENDMENT printed in §13 (below).***)


`route_bijection()` (`src/server.rs:86-118` — **`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27: in force **`src/server.rs:86-126`** with **`22`** rows**) carries **21** rows: **11** CRUD paths (verbatim from
`ENGINE_ENDPOINTS`, `src/wire/crud.rs:785-800`, itself **11** rows) + **3** retrieval-trio (`POST /rag/query`,
`GET /rag/stream`, `GET /engine/status`) + **3** U4 rows (`GET /changes`, `GET /wikis/:id/nodes`,
`GET /wikis/:id/edges`) + **4** `A2` override rows (`POST /graph/communities`,
`POST /graph/communities/:id/summary`, `POST /graph/entities/resolve`, `POST /graph/facts/merge`). The live
`router()` declares **18** `.route()` calls *(→ **`19`**)* for those **21** rows *(→ **`22`**)* (`/documents`, `/documents/:id` and `/wikis` each
register two verbs on one path — `src/bin/gnosis_server.rs:955`/`:956`/`:961`; the fourth multi-verb pair is the
**CRUD-registration** count `8`, not a fourth two-verb path: `:955`/`:956`/`:961` are the **three** two-verb paths,
`8` registrations − `3` two-verb paths = `5` single-verb CRUD registrations, `3 × 2 + 5 = 11` ✔). **`AUTH` adds no
row to either.**

***(AUTH REMAND ROUND 1, 2026-09-22 — F-1 census: every occurrence of the `.route()` count in this file reads
**18**; `14` survives only inside dated pre-`A2` records (§2.1) and in other files' own histories. Any source-text
needle a TestWriter writes against the bin's `.route(` list must count **18**, not 14 — a needle pinned at `14`
would pass on the **pre-`A2`** tree and is therefore a falsifiable-error in the red set, not a convenience.***)***

### 2.3 The configuration read set — **FIVE, and `AUTH` adds none**

**Measured, and asserted in force by `P-TP-6`'s closure witness `RT(1)`** (`tests/props_gnosis_server.rs:11027-11056`):
`u6_count(src, "std::env::args()") != 1` fails ⇒ the bin carries exactly **one** `args()` read (the `--port` parse);
`u6_count(src, "std::env::var(") != 4` fails ⇒ exactly **four** `var(…)` sites; and each of the four literals
(`"GNOSIS_SERVER_OLLAMA_URL"`, `"GNOSIS_SERVER_OLLAMA_MODEL"`, `"GNOSIS_SERVER_OLLAMA_TIMEOUT_MS"`,
`"GNOSIS_SERVER_STORE_PATH"`) must occur **exactly once**. The closed set is therefore
**FIVE configuration reads**: one `args()` + four `var(…)` = **`1 + 4 = 5`**.

**The consequence this unit must not disturb, and does not:** `AUTH` introduces **no** env var, **no** CLI flag and
**no** file path — its secret arrives through the **spawn channel** (§3) — so `RT(1)`'s two counts
(`1` and `4`) stay exactly what the witness reads, and **`P-TP-6`'s witness needs no edit**. (This is the measured
core of why the gate record priced the hand-off cheaper than the `0600` file: `durable-store-spec.md` §5.2 item 1's
*"extend the **CLOSURE** source-text witness from **four** read forms to **five**"* amendment is the precedent — a
sixth form would owe that whole same-pass set again.)

### 2.4 The §5.5 transport-code family as landed (the five + the one already outside it)

| # | code | status | where it is produced | `DecodeError` variant |
| --- | --- | --- | --- | --- |
| 1 | `invalid_json` | **400** | `decode_error_response` (`src/bin/gnosis_server.rs:73-86`) | `InvalidJson(String)` |
| 2 | `invalid_envelope` | **400** | the same renderer | `InvalidEnvelope(String)` |
| 3 | `unsupported_schema_version` | **400** | the same renderer | `UnsupportedSchemaVersion(u32)` |
| 4 | `unknown_id_format` | **400** | the same renderer | `UnknownIdFormat(String)` |
| 5 | `unknown_method` | **422** | the same renderer | `UnknownMethod(String)` |

Those **five** are the §5.5 table's decode-sourced rows (`p2-gnosis-server.md:1546-1553`), and the code mapping is
the pure `sibling` `request_decode_code` (`src/wire/query.rs:339-350`), total over exactly those five variants with
`None` outside the domain. **NEW-2 is the renderer of those five, not a sixth code** — the in-force reading `A2`'s
remand settled (`a2-override-routes-spec.md` §1 note / §15's cell: *"**5** codes, whose one renderer is NEW-2"*).
***(AUTH REMAND ROUND 1, 2026-09-22 — `A2`'s "**5** codes" is that record's own date and is kept verbatim above as
its dated record; in force, after `AUTH` lands, the **§5.5 family** is **6** (these five plus `unauthenticated`,
§5.3) and the **tree** carries **7** transport spellings (these five + `resync_required` + `unauthenticated`) —
§5.3's enumeration is the count that reproduces.***)***

**The tree already carries a sixth transport code (a SEVENTH once this unit lands), and it is NOT in the §5.5
table:**
`resync_required` (`400`), produced by `resync_required_response` (`src/bin/gnosis_server.rs:521-533`), pinned by
**`U4` §3.9** as *"the single, new, transport-level code (not a `StoreError::wire_code()`, not a §11 row)"* and by
`u4-cursor-paged-reads.md:592` as *"**not** one of the five request-decode transport codes"*. **Measured
consequence:** the family the *disjointness* clause quantifies over is **wider than the §5.5 table**, and no
existing assertion counts the wider family except the per-test arrays (§6 item 6).

### 2.5 The five route classes (the layer's coverage, in derivable terms)

Classification criterion: **the request-encoding shape** a route consumes (not the path, and not the handler). The
**21** rows *(→ **`22`**)* partition **exactly**, with **no remainder**: *(**`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27: the partition holds at **22** rows over **21** non-exempt + 1 exempt***)

| class | member rows | count | how the class is driven in the blind probe |
| --- | --- | --- | --- |
| **C1 — CRUD envelope** (`POST`/`GET`/`DELETE` with a JSON `Envelope`) | the **11** `ENGINE_ENDPOINTS` rows | **11** | one probe per member |
| **C2 — override envelope** (the `A2` family, `POST` only) | the four `POST /graph/…` rows | **4** | one probe per member |
| **C3 — query POST** | `POST /rag/query` | **1** | its own leg |
| **C4 — SSE** | `GET /rag/stream`, `GET /changes` | **2** | **both** members, token-less **and** with a token |
| **C5 — paged read** | `GET /wikis/:id/nodes`, `GET /wikis/:id/edges` | **2** | **both** members |
| | | **`11 + 4 + 1 + 2 + 2 = 20`** | |

**The remaining row is `GET /engine/status`** — the exempt route — which is **not** probed for `401`-vs-`200` but for
*"reachable without the token, and carrying no store content"* (§4.5). **`20 + 1 = 21`** ✔ — the whole table, with
no row unclassified and no row double-counted. *(This is why the brief's "five route classes" is stated here as five
**request-encoding** classes over twenty rows plus one exempt row: a "five" over the 21 rows *(→ **22** rows, **21** non-exempt)* would not reproduce.)*

### 2.6 The exempt route's landed surface (the no-store-content predicate's basis)

`GET /engine/status` is `engine_status_handler` (`src/bin/gnosis_server.rs:494-502`), which is
`(StatusCode::OK, Json(health(&status, &store.ontology_status())))` — the `HealthReport` shape (`src/wire/status.rs:14-29`), whose **eight**
top-level wire keys are `schemaVersion`, `idFormat`, `state`, `version`, `subsystems`, `lastError`, `durability`, `ontology`:
`schema_version` is `current_schema_version()` (a compile-time constant), `id_format` is the frozen
`ID_FORMAT_OPAQUE_STRING_V1` literal, `state` is one of the four `EngineState` variants (`src/store/mod.rs:647-652`),
`version` is `env!("CARGO_PKG_VERSION")` (`:6102`), `subsystems` is the six-`bool` `EngineSubsystems` (`:658-665`),
`last_error` is `None` or **one of the four fixed literals** — `"the configured embedding provider is unreachable"` (`Unreachable`), `"the configured embedding provider cannot produce usable embeddings"` (`Unusable`, U13b's V-8.3), `"the ontology registry is invalid"` (O5's §6.5 invalid-registry sentence), or `"the store's vector width does not match the provider's"` (D-41's additive width-mismatch cause, 2026-12-14; §11 row 23 `embedding_dimension_mismatch`)
(`:6104-6108`) ***(U11, 2026-12-09 — the literal moved from the old generic sentence
`"a non-core subsystem (embedding/reranker) is unavailable"`, which blamed a subsystem the
status can report as wired; the rest of §2.6 is unmoved. See `engine-wire-contract.md`
§12 V-8.2's dated amendment and `docs/defects.md` `U5-ADV-3`.)***, `durability` is one of the three literals `"durable"`/`"in-memory"`/`"disabled"`
(`src/wire/status.rs:21-28`), and `ontology` is O5's additive registry summary `{version, valid, counts:{nodeTypes,
relationshipTypes, properties, constraints}}` (`docs/specs/ontology-surface-spec.md` §6.5; the counts are custom entries
only). **No field carries corpus, document, node, edge, fact, community, journal or
path content** — that is the predicate §4.5 pins.

### 2.7 The spawn-helper blast radius (measured)

***(DOC-REVIEW gate, gate 7+8 CONSOLIDATED, 2026-09-27 — THE IN-FORCE CENSUS IS **17** BIN-TARGET `Command::new`
SITES OVER **11** TEST FILES (`12` helper-resident + `5` inline), and the `Command::new` sweep finds **19** matches.
Instrument: a line-level sweep of `tests/` for `Command::new`, then a per-match target classification (this pass).
The `16`/`10` reading this section pins in the table and in the exclusions below is the **SPEC-PASS** figure and is
kept verbatim as that dated record — it is superseded in fact by the blind set's own arrival, which adds one
bin-target site (`tests/blind_auth_transport_greens.rs:679`, the gate-5 driver the spec's §12 item 6 already counts
as the third new target). **The measured elements, by file:** `tests/gnosis_server_e2e.rs` `:143`/`:1377`,
`tests/blind_p2_gnosis_server_greens.rs` `:262`/`:310`, `tests/blind_u2_query_post_greens.rs` `:176`,
`tests/blind_u3_status_honesty_greens.rs` `:323`, `tests/blind_u4_cursor_paged_reads_greens.rs` `:125`,
`tests/blind_u5_boot_vector_index_greens.rs` `:635`, `tests/blind_u6_vector_index_freshness_greens.rs` `:493`,
`tests/props_u4.rs` `:612`, `tests/u4_cursor_paged_reads_conformance.rs` `:342`,
`tests/blind_dd1_durable_store_greens.rs` `:1767`/`:1802`/`:1825`/`:1872`/`:1935`, and **the blind set's own**
`tests/blind_auth_transport_greens.rs:679` ⇒ `2 + 2 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 5 + 1 = 17` sites over
`10 + 1 = 11` files ✔. Still **excluded**, by the same rule: `tests/blind_a1_authorship_provenance_greens.rs:1976`
(a test-binary re-exec, `std::process::Command::new(&exe)`) and `tests/eval_harness.rs:802` (target
`CARGO_BIN_EXE_gnosis-eval`, a different binary) ⇒ `17 bin sites + 1 a1 re-exec + 1 gnosis-eval spawn = 19` ✔
against the measured `Command::new` count. **All 17 bin-target sites carry the frame read** — measured: **13** test
files carry the `gnosis-server: transport token: ` prefix literal (the blind set's own `FRAME_PREFIX` included), no
site pins `.stdout(Stdio::null())` any longer (the two surviving `Stdio::null()` pins are `stderr`/`stdin`, on the
`blind_u4_*` and `a1` targets), and the `props_dd1.rs`/`blind_dd1_*` line numbers this note prints are this pass's
reading, not contract tokens. **No figure that carries a register, cap, term or criterion moves by this
correction:** §6.2 row 12's obligation is discharged by the wider set, §12 item 6's `53 ⇒ 56` arithmetic counts
**targets**, not spawn sites, and the `e2e` additions of §6.2 row 13 are unmoved.***

***(AUTH REMAND ROUND 1, 2026-09-22 — F-2 re-measurement. The pre-remand text below is kept verbatim as the
superseded record; at that pass the census was **16 spawn sites in 10 test files**, of which **11 sat inside a
spawn-helper fn** and **5 are inline in `#[tokio::test]` bodies** (in force: **17/11**, **12** + **5**), and the
`Stdio` characterisation is corrected as stated after it.***

**Superseded text, verbatim (pre-remand):** *"**10 test files** reference `CARGO_BIN_EXE_gnosis-server`, and they
define **12 distinct spawn-helper functions** over **12 spawn sites**: `gnosis_server_e2e.rs:59`/`:1289`,
`blind_p2_gnosis_server_greens.rs:180`/`:227`, `blind_u2_query_post_greens.rs:94`,
`blind_u3_status_honesty_greens.rs:241`, `blind_u4_cursor_paged_reads_greens.rs:64`,
`blind_u5_boot_vector_index_greens.rs:530`/`:542`/`:556`, `blind_u6_vector_index_freshness_greens.rs:417`,
`props_u4.rs:532`, `u4_cursor_paged_reads_conformance.rs:262`; plus
`blind_dd1_durable_store_greens.rs:1729`/`:1763`/`:1785`/`:1831`/`:1891` and
`blind_a1_authorship_provenance_greens.rs:1976`, which spawn the bin **directly**. Of these,
`blind_u4_cursor_paged_reads_greens.rs:78-79` and `blind_u6_vector_index_freshness_greens.rs:428` and
`blind_dd1_durable_store_greens.rs:1735`/`:1769`/`:1791`/`:1837`/`:1898` set `.stdout(Stdio::null())` — **they drop
the hand-over line by construction, and must stop dropping it** (§6 item 5). *(The change-analysis's **`9` spawn
helpers** is its pass-time figure; the measured count this pass is **12 helpers / 12 sites**, and §14 item 10 records
the difference as a numeric residual rather than silently adopting either.)*"*

**In force — the census, by **`Command::new`** sites whose target is the bin (instrument: a line-level sweep of
`tests/` for `Command::new`, then a classification of each match's target expression):**

| # | file | spawn site(s) | in a helper fn? |
| --- | --- | --- | --- |
| 1 | `tests/gnosis_server_e2e.rs` | `:64`, `:1292` | **both** helpers (`spawn_server()` `:59`, `spawn_server_without_provider()` `:1289`) |
| 2 | `tests/blind_p2_gnosis_server_greens.rs` | `:185`, `:230` | **both** helpers (`spawn_server()` `:180`, `spawn_server_without_provider()` `:227`) |
| 3 | `tests/blind_u2_query_post_greens.rs` | `:99` | helper (`spawn_server()` `:94`) |
| 4 | `tests/blind_u3_status_honesty_greens.rs` | `:246` | helper (`spawn_server_without_provider()` `:241`) |
| 5 | `tests/blind_u4_cursor_paged_reads_greens.rs` | `:66` | helper (`spawn_server()` `:64`) |
| 6 | `tests/blind_u5_boot_vector_index_greens.rs` | `:558` | helper (`spawn_server(&[(…, Option<&str>)])` `:556`; the two wrappers `:530`/`:542` call it and spawn nothing themselves) |
| 7 | `tests/blind_u6_vector_index_freshness_greens.rs` | `:417` | helper (`Spawned::start()` `:412`) |
| 8 | `tests/props_u4.rs` | `:535` | helper (`spawn_server()` `:532`) |
| 9 | `tests/u4_cursor_paged_reads_conformance.rs` | `:265` | helper (`spawn_server()` `:262`) |
| 10 | `tests/blind_dd1_durable_store_greens.rs` | `:1729`, `:1763`, `:1785`, `:1831`, `:1891` | **none** — all **five** are **inline in `#[tokio::test]` bodies** (`dd1g28` `:1725`, `dd1g29` `:1758` with its **second** spawn `:1785`, `dd1g30` `:1807`, `dd1g31` `:1886`) |
| | | **`2 + 2 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 5 = 16` sites in **10** files** (SPEC-PASS FIGURE — in force **`16 + 1 = 17` sites in `10 + 1 = 11` files**, the blind set's `blind_auth_transport_greens.rs:679` added; see the dated marker at this section's head) | **11** helper-resident + **5** inline = **16** ✔ (in force **12** + **5** = **17** ✔) |

**EXCLUDED from the radius — `tests/blind_a1_authorship_provenance_greens.rs:1976`.** That site is a
**test-binary re-exec** (`std::process::Command::new(&exe)` where `exe = std::env::current_exe()`, `:1975`), i.e. it
restarts the **test harness's own binary** to run one `#[test]` in child mode; it is **not** a bin spawn, it opens no
port, and it therefore carries **no token obligation**. It is named here so a later reader does not re-add it.

**EXCLUDED — the EIGHTEENTH `Command::new` site, `tests/eval_harness.rs:802` (AUTH-R4-8).** The census above is
**16** bin-target sites, and the `a1` exclusion above is the **17th** `Command::new` match (a test-binary re-exec). The
**`Command::new` sweep finds eighteen**, and the eighteenth is
**`tests/eval_harness.rs:802`**, whose target expression is **`CARGO_BIN_EXE_gnosis-eval`** — the **`gnosis-eval`**
binary, a **different** program from `gnosis-server`. It is excluded on the same ground and by the same rule as the
`a1` site: it **spawns no `gnosis-server`**, opens no engine port, and receives **no hand-over line**, so it carries
**no token obligation** — and it must **not** be edited by this unit's spawn pass (§6.2 row 12: *"all **16** spawn
sites"*). It is named here for the same reason the `a1` site is: so the sweep's arithmetic reproduces
(`16` bin sites + `1` `a1` re-exec + `1` `gnosis-eval` spawn = **`18`** ✔ against the measured `Command::new` count),
and so a later reader does not re-add a site that owes nothing.

**The `Stdio` characterisation, corrected.** **Seven** sites in **three** files pin `.stdout(Stdio::null())` —
`blind_u4_cursor_paged_reads_greens.rs:78`, `blind_u6_vector_index_freshness_greens.rs:428`, and
`blind_dd1_durable_store_greens.rs:1735`/`:1769`/`:1791`/`:1837`/`:1898` (`1 + 1 + 5 = 7`). Those seven **drop the
hand-over line by construction**. The other **nine** of the sixteen sites pin **no `stdout` at all**, so the child
**inherits** the harness's stdout — and the token line would go to the harness's own stdout, **unreadable to the
test** (a redirected/CI-captured stdout is not a pipe the helper reads). *"Nine inherit"* is therefore not a milder
failure than *"seven null"*; it is the same failure with a different mechanism. The true obligation, stated once:

- **§6.2 row 12's obligation** (the `16` below is this section's spec-pass count; **in force it covers all **17** bin-target sites, the blind set's `tests/blind_auth_transport_greens.rs:679` being the 17th — and it is discharged on every one of them, measured this pass):** all **16** spawn sites must (a) pin `.stdout(Stdio::piped())`, (b) read **one**
  framed line and take it as the token, and (c) attach `Authorization: Bearer <token>` to every request except
  `/engine/status` — **including the five inline spawns in `blind_dd1_*`**, which are not inside a helper and
  therefore cannot inherit a helper's fix.
- *(The change-analysis's **`9` spawn helpers** remains its pass-time figure; §14 item 10 records the difference as a
  numeric residual. The pre-remand `12 helpers / 12 sites` is superseded above and is not reprinted as in force.)*

### 2.8 The dependency graph (the CSPRNG disclosure, re-verified)

`Cargo.toml` (`:8-22`) declares `serde`, `serde_json`, `tokio`, `sha2`, `reqwest`, `futures`, `axum = "0.7"`.
`Cargo.lock` contains **two** `getrandom` versions: **`0.2.17`** (pulled by `ring 0.17.14` → the `reqwest`/`rustls`
TLS path, `Cargo.lock:1060-1072`) and **`0.4.3`** (pulled by `tempfile 3.27.0`, `Cargo.lock:1375-1384`). Both are
**already in the graph**; `gnosis` itself has no direct `getrandom` line. `subtle` is likewise already present
(`Cargo.lock:1299`) but is **not** proposed as a dependency (the comparison is a body rule, §4.3).

***(AUTH REMAND ROUND 1, 2026-09-22 — N-4: the claim stated here is the **LOCK-LEVEL** claim it actually is, and no
wider. Reading the lock's own two package entries in force: `name = "getrandom", version = "0.2.17"` (`Cargo.lock`
`:407-408`) and `name = "getrandom", version = "0.4.3"` (`:418-419`) — **no new locked source and no version move**
follows from the direct line, because `0.2` is exactly the version the lock already carries. **The build-level
resolution** — that a direct `getrandom = "0.2"` line resolves to that same locked `0.2.17` under the repo's
resolver (and not to a freshly fetched patch) — is an **Implementer confirmation**, not a claim this file can make
from the lock alone; §14 item 8 keeps that instruction, and §13.5 item 3's exclusion of the manifest line from the
register (a manifest line is not a state space) is unchanged. The API this file pins is `0.2.17`'s own: see §7.1.***)***

---

## 3. The mechanism — the spawn-channel hand-off

### 3.1 The decision, pinned (not re-litigated)

**The bin generates `32` CSPRNG bytes and hands them to the consumer as ONE LINE on the stdout pipe the consumer
opened, BEFORE the bind — never an env var, never argv, never a file.** The shell treats the token as **opaque** and
**never logs** it.

### 3.2 The two priced alternatives, refused in terms

- **(a) An operator-supplied `0600` file at a supplied path — REFUSED as the costlier remedy.** Its *path* would be a
  **sixth configuration read**, which owes the closed-set amendment's **full same-pass set** (§2.3), i.e. it would
  move `P-TP-6`'s witness (`1`+`4` ⇒ `1`+`5`), the read-form sweep, `p2`'s §9.5.6 closure clauses and the C-4
  closure — for a remedy the user explicitly refused on price (`:53`).
- **(b) OS-level socket isolation — priced and NOT CHOSEN.** It is a **transport change** (a Unix-domain socket, peer
  credentials): the bin is **TCP-only** today (`TcpListener::bind`, `:1225`), so choosing it would make this unit a
  transport unit as well, and the loopback bind is pinned by `p2` §4. **Not a rejection on merit; a rejection on
  scope.**

### 3.3 The hand-over, in terms (step **14b**)

- **Where:** after the last state mutation of the boot (`store.set_engine_state(state)`, `:1222`) and **before**
  `TcpListener::bind` (`:1225`). The contract calls this position **step 14b**; it is the position §5 of `main`'s
  numbered table in §2.1 records.
- **What:** **exactly one line**, terminated by **one** `\n`, on **stdout** (never stderr). Its frame is pinned in
  §7.3.
- **Completion:** the write **and** the flush must both succeed **before the bind is attempted**; a failure is the
  fail-closed arm's second trigger (§8.2).
- **Cardinality:** the line is written **at most once per boot process**, and **never** a second time (a later boot,
  a reload or a re-bind cannot re-emit it in the same process).
- **Ordering consequence the consumer test helpers depend on:** the line is observable **before** the port answers.
  A consumer therefore reads the line **first** and then polls `/engine/status`; the reverse order is not required
  (the status route is exempt) but is also not a substitute — a helper that polls first and never reads the line has
  no token and will fail every non-status assertion.

### 3.4 The accepted exposure — **R-A**, quoted and localized

**The exposure is ACCEPTED and DOCUMENTED** (`:30`/`:53`): a launcher that redirects the child's stdout to a
**world-readable file** **leaks the token** — *"an operator-visible leak, invisible to the test suite"*. The contract
records it here so it is discoverable from the unit's own artifact, states that **no engine-side mitigation exists**
(short of the refused alternatives), and adds it to the residual list (§14 item 1). **Trigger:** any launcher
redirecting the child's stdout away from a pipe owned by the consumer. **Cost:** a token readable by any local
process that can read that file, for the life of the boot.

**The SAME accepted class, named as its second member (N-3): the operator's terminal.** The trigger above is not
the only channel in the class. When the child is started **from an interactive shell without stdout redirection**,
the hand-over line is printed to the **operator's terminal** — and from there it enters the **terminal emulator's
scrollback buffer**, the shell's session log if one is active (`script(1)`, a logging terminal/session multiplexer),
and any screenshot or screen-sharing of that window. Those are **world- or session-readable in exactly the way the
redirected-file trigger is**, and they are **equally invisible to the test suite** (the tests always *are* the
consumer and always open the pipe themselves). **Disposition: the same acceptance, not a new one** — the exposure
class is *"any sink other than a pipe owned by the consumer"*, the **`0600`-file remedy is refused for the same
price reason** (§3.2), so naming the terminal adds a **trigger form** to an accepted residual rather than a new risk
row. What it does change is the **operator guidance** the appendix owes the consumer (§10 clause 1: *never log it,
never echo it, never write it to a file, a crash report, a bug-report dump or a UI diagnostic*) — the terminal is the
one sink an operator creates **by accident**, so clause 1's list is the mitigation surface, and it is a
**consumer-side** obligation with no engine-side test (§14 item 6).

---

## 4. The per-request layer (the enforcement point)

### 4.1 Placement — one outermost layer, wrapping the whole router

**The requirement, pinned: exactly ONE per-request layer, applied OUTSIDE every `.route()` call — the whole
`router()` for every method and every path — with only `/engine/status` exempt.** Consequences a TestWriter can
derive, and that the contract states so they are not re-decided:

- **(a) A bind-time refusal alone is INSUFFICIENT**, and a reload could bypass it: the enforcement is **per request**,
  not per boot. **The ONE layer is installed by the ONE seam call** (§4.4: `wrap_with_transport_auth`, **fallible** —
  `Ok` on a usable token, `Err(TransportAuthError::UnusableToken)` on an unusable one, never a panic and never an
  unwrapped passthrough), and the bin's refusal to serve on `Err` is a **boot-time** refusal that **adds to** — and
  never replaces — the per-request check.
- **(b) There is no per-route registration**, so **no route can be forgotten** and **no route can be added
  "unauthenticated"** by a later unit without deleting the layer. `route_bijection()` stays **21** rows *(**`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — **`22` in force**; the containment claim is unmoved)* and contains
  **no** auth row.
- **(c) The layer runs BEFORE route resolution.** An unauthenticated request never reaches path matching, so the
  observable order is **`401` first, then routing** — the exact pair `A2`'s `P-IM-43` and `R-L9` (vii) were
  conditioned on (`a2-override-routes-spec.md` §9.2 (vii): *"a token-less one answers **401 first** … the 401-vs-404
  pair is itself the assertion that auth precedes routing"*). **A token-less `POST /graph/nope` and a token-less
  `GET /no-such-route` therefore both answer `401`, not `404`.**
- **(d) The exempt route is the layer's only skip, and the comparison is a PATH comparison (N-2).** The decision is
  made on the **request path component only**, compared **exactly** (no prefix match, no suffix match, no case
  folding, no normalization). Precisely: the layer reads the URI's **path** (the RFC 3986 path component, i.e.
  **excluding** any `?query` and any `#fragment`) and compares it byte-for-byte with the ten-character literal
  `/engine/status`. `/engine/status`, and **only** it, is exempt. The near-miss and variant cases, each pinned:

  | probe | outcome | why |
  | --- | --- | --- |
  | `/engine/status?x=1` (any query string) | **EXEMPT** — the query is **not part of the compared path**, and §4.6 already forbids any query parameter from being a token carrier, so this is not a bypass | the comparison reads the path component; the query is never consulted |
  | `/engine/status/` (trailing slash) | **NOT exempt ⇒ `401`** token-less | byte-for-byte inequality; the router has no trailing-slash registration and no `NormalizePath` layer, so the token-*carrying* form would be the route's own answer |
  | `/Engine/Status` (case variants) | **NOT exempt ⇒ `401`** token-less | byte-for-byte inequality (axum's own matching is likewise case-sensitive) |
  | `/engine/statuses` (suffix) | **NOT exempt ⇒ `401`** token-less | no prefix/suffix matching exists |
  | `/engine/status/../documents` (a path that *resolves* to another route) | **NOT exempt ⇒ `401`** token-less | the layer compares the **request path as received**; it performs **no** dot-segment normalization, so nothing is exempted by spelling a path that merely denotes the status route |
  | `//engine/status` (an empty leading segment) | **NOT exempt ⇒ `401`** token-less | same rule: no normalization |

  **The rule a TestWriter derives:** there is exactly **one** exempt byte-string, equality is the only relation used,
  and no variant of the spelling is a second home for the exemption.

### 4.2 The per-request decision (total over its inputs)

For a request `R`:

1. **If `R.path == "/engine/status"`** ⇒ **pass through** to the router, with **no** token comparison and **no**
   header requirement. (This is the cold-start consumer's readiness read; every landed spawn helper polls it before
   any handshake — `gnosis_server_e2e.rs:77-88`, `blind_u5_boot_vector_index_greens.rs:577-588`.)
2. **Otherwise** ⇒ the request must present the token (§4.6). On **any** failure the outcome is the pin of §5.1.

**Totality, stated because it is a contract claim:** every request falls into exactly one of those two branches;
there is no third outcome, no fallback and **no state in which a request is served without a successful comparison**
on a non-exempt path. A failure is **not** retried, **not** downgraded to a read-only allowance, and produces **no**
engine side effect: the store is never touched, no journal entry is written, `epoch()` is unmoved.

### 4.3 The comparison — constant-time over the full token

**The required property (the invariant, not a claim about a clock):** the comparison over the presented token and
the boot's token examines **all** token bytes regardless of what the presented value is. Stated as the **structural**
claim the instrument (§4.3's probe) can actually bear, the invariant forbids exactly three things — and the contract
names them as prohibitions rather than describing a shape, so a red set can falsify each one:

1. **No early exit** — no `break`, no `return`-out-of-the-middle, no `?`-propagated bail, and no iterator
   combinator that stops on a match, anywhere **after** the token bytes have begun to be examined;
2. **No prefix acceptance** — no comparison that can succeed on a strict prefix of the token (`starts_with`,
   `token[..n] ==`, a length-gated `==`), and no success path that does not require **every** byte to have been
   examined;
3. **No branch on the match count** — the amount of **token-dependent** work does not vary with the number or the
   position of matching bytes: no counting of matches, no indexing by a match position, no conditional whose
   predicate is *"how many bytes matched so far"*.

**What is NOT forbidden (F-16, and the pre-remand text is superseded here):** the token `return` inside the
comparator's body is **not** itself a violation — a comparator whose **final** statement is `return acc == 0` (or
which ends in an expression whose value is the accumulator) exits early in **no** sense that an observer can
measure, because every byte has already been examined. Likewise a **branch on the presented value's LENGTH** is not
forbidden **in itself**: what is forbidden is a branch that makes a **differing length a distinguishable timing
class**, i.e. one that skips the byte loop. The **handling of the wrong-length case is required**: a presented token
shorter or longer than the boot's token is **still refused** (§4.6's tenth form), and it is refused by the same
single final comparison, **not** by a pre-loop length check that returns early.

**The instrument — a SOURCE-TEXT PROBE, not a timing test (decided here, with its rejected alternative):** the
comparator is a **named, private, single-purpose function** in the lib, and the row's instrument is a source-text
probe over that one function's own text. **The alternative — a timing test — is REJECTED**, and the reason is
honesty, not convenience: no `cargo test` target can make a timing measurement of a sub-microsecond comparison
**that is not dominated by noise**; a test that slept, averaged, or thresholded would be either flaky or vacuous, and
a *"constant-time"* claim asserted by a flaky test is worse than no test because it certifies the wrong thing. The
probe's needles are pinned in §13.1 **`P-IM-46`** so the red set is mechanical, and the needles are derived from the
**three prohibitions above** — not from a blanket *"the token `return` must not appear"* reading, which the
pre-remand text carried and which the instrument could not bear. **The consequence, disclosed:** a
comparator that satisfies the probe but is constant-time only by accident of the current optimizer is **not**
detected; the probe certifies the **structure** the contract mandates (the repo's existing source-text-witness
precedent: `P-TP-6`'s `RT(1)`–`RT(3)`, `P-IM-18`'s composition witness, `P-SM-11`'s signature witnesses).

### 4.4 The hermeticity plan (no secret needed to run `cargo test`)

- **The lib's default is auth-OFF, and that default IS the default path**: a router assembled through the lib's
  default path requires **no** token and behaves exactly as today's router — the lib's own entry point is **unwrapped
  by default**, and the lib exposes **no** "OFF entry point" and no OFF switch (there is nothing to switch off: the
  default is the absence of the wrapper). This is what makes
  *"`cargo test` must still pass with no secret, in both environment states"* true.
- **The on path is asserted through a test-visible WRAP seam with an explicitly supplied secret** — a **new
  public lib seam of SIX items** (the `boot_wiring` / `build_boot_vector_index` / `compose_boot_indexes` /
  `provider_client` F11-seam precedent, `src/lib.rs:103-123`, `:145-160`, `:162-170`, `:187-190`), priced as part of
  this unit (§6 item 1). Its **signatures and semantics** are pinned in §13.1 `P-IM-48` — **including its error
  type**: the wrapper is **fallible**, and the error enum is part of the seam the test names.
- **The seam is a WRAPPER, and this is the adjudicated shape (F-4).** The bin's route registrations reference
  handlers that are **`[[bin]]`-private items**, so **no lib item can assemble the bin's route set** — a lib-side
  "router constructor" is impossible by construction, and the pre-remand phrasing (*"a router builder parameterized
  by the store"*) is **superseded**. **In force the lib exposes exactly ONE wrapper entry point, taking an
  already-built `axum::Router`:**

  ```rust
  // src/lib.rs (the F11 lib-visible-seam precedent; one item, one home)
  pub fn wrap_with_transport_auth(
      app: axum::Router,
      token: AuthToken,
  ) -> Result<axum::Router, TransportAuthError>
  ```
  …**and the seam's error type, pinned by name and by its minimal variant set (AUTH-R2-1)** — a **lib-visible** item
  beside the wrapper, re-exported at the crate root under the same F11 precedent:

  ```rust
  // src/auth.rs — the seam's ONE error type (lib-visible, re-exported at the crate root)
  pub enum TransportAuthError {
      /// The declaration carried no usable token (empty / wrong length) ⇒ refuse, never wrap.
      UnusableToken,
      /// The OS CSPRNG call failed ⇒ refuse, never proceed with a predictable buffer (trigger 3, §8.1).
      CspRngUnavailable,
  }
  ```

  **The seam's OTHER four items, pinned by exact `pub fn` spelling and visibility (AUTH-R4-2; the canonical numbering
  is §0's SEAM-ITEM NUMBERS marker — the round-2-time spelling that numbered the wrapper (5) and the constructor (6) is
  superseded, AUTH-R4-4).** The items whose spellings the round-4 pass found **unpinned** are pinned here, each with
  its byte type, its error channel and its visibility, so a TestWriter never has to choose a visibility the red set
  then contradicts:

  ```rust
  // src/auth.rs — item (2): the fallible, lib-visible constructor (AUTH-R3-2)
  pub fn try_from_declared_bytes(bytes: &[u8]) -> Result<AuthToken, TransportAuthError>

  // src/auth.rs — item (3): the GENERATOR — lib-visible and callable (the bin calls it; a test draws
  // two tokens through it, §7.5). 32 bytes, OS CSPRNG; `Err` = `getrandom` 0.2.17's failure (trigger 3, §8.1).
  pub fn generate_declared_secret() -> Result<[u8; 32], TransportAuthError>
  //   (the 32 bytes are a type-level `[u8; 32]`, not a length-checked `Vec<u8>`; the generator calls item (2)
  //    internally, so a generated value is by construction a valid `AuthToken` and §7.1's shape stays `[u8; 32]`)

  // src/auth.rs — item (4): the HAND-OVER HELPER. The writer type and the error channel are NAMED:
  // `std::io::Write`, and `std::io::Error` (the writer's own error, propagated — never re-spelled).
  pub fn write_secret_line<W: std::io::Write>(writer: &mut W, token: &AuthToken) -> Result<(), std::io::Error>

  // src/auth.rs — item (5): the comparator — module-private BY DESIGN (see below).
  // Its shape is the row's business, not its name's: it takes the boot's token and the PRESENTED value's
  // bytes (a wrong-length presentation included — §4.6's tenth form), and it examines every byte of the token.
  fn tokens_equal(token: &AuthToken, presented: &[u8]) -> bool

  // src/lib.rs — item (6): the ONE wrapper entry point (AUTH-R2-1), re-exported at the crate root
  pub fn wrap_with_transport_auth(app: axum::Router, token: AuthToken) -> Result<axum::Router, TransportAuthError>
  ```

  **The item-(5) exemption, stated where the item is (AUTH-R4-2):** item (5) is **module-private by design**, and its
  signature above is **its shape, not its name** — a TestWriter may name the comparator fn differently; what it must
  not do is make it **the second place** the comparison is spelled, because `P-IM-46`'s probe asserts **one** such fn
  exists in `src/` and that its text carries no early exit, no prefix acceptance and no branch on the match count.
  *(This is the one item of the six whose exact spelling is therefore **not** a contract token — the difference is
  deliberate and is why the visibility rule's REJECTED reading below names the generator and the helper, not this
  item.)*

  **The visibility rule, with its REJECTED reading and that reading's cost (AUTH-R4-2, dropping the two-reading
  licence the pre-remand text carried as *"module-private or `pub`"*).** Items **(1)–(4)** and **(6)** are
  **lib-visible and re-exported at the crate root**; item **(5)**, the comparator, is **module-private by design**.
  **The REJECTED reading** — *"the generator and the hand-over helper may be module-private"* — is **refused**, and its
  cost is exactly three cells that require the call: §6.1 row 2(b) (the **bin** calls the generator), §7.5 (a test
  draws **two** tokens through the generator), and `P-IM-47`'s terms (a **capture-buffer** round trip and a
  **failing-writer** arm both call the helper) — a module-private spelling would make all three unspellable and would
  leave the failing-writer arm with no lib-visible entry point at all. **What is asserted about item (5)**, since it is
  exempt from the visibility rule: it is **the only spelling of the comparison in `src/`** (`P-IM-46`'s one-site limb)
  and **no other `==`-over-the-token site exists** — asserted by `P-IM-46`'s source-text probe, not by being named in a
  test's `use` list. **`P-IM-48`'s "pinned by name and Rust spelling" claim, narrowed so it is TRUE of all six items:**
  items **(1)–(4)** and **(6)** are pinned **by name, by exact Rust spelling and by visibility**; item **(5)** is pinned
  **by name and by the structural probe over its own text** — and is **exempt from the visibility limb by design**,
  with *"the comparator is module-private"* and *"the probe reads its text via the source-text instrument, never by a
  call from another crate"* the two assertions that replace the call. **The error type is not a seventh item:** it is
  the **signature half of items (2), (3) and (6)** — the same type, one variant per refusal class, so the bin's single
  refusal line can name the class (§8.2) and neither variant names the token or its length (§7.4).

  **Why the error type exists at all, and why the bare-`Router` return is SUPERSEDED (AUTH-R2-1, adjudicated):** §8.1's
  trigger 1 requires a **fail-closed refusal at the seam** — a declared-but-unusable token must yield **no wrapped
  router** — and a signature with no error channel cannot express that, so `P-IM-48`'s invariant, its
  *"1 unusable-token arm"*, and §14 item 3's *"all three arms are deterministic"* would all have been
  **underivable**: a TestWriter could only have **invented** an error type, which is the exact failure the round-1 F-4
  remand removed. **The variant set is ONE per refusal CLASS — TWO in force (AUTH-R4-1/R4-2):** `UnusableToken`
  (returned by item (2), and by item (6)'s guard, for a declaration that is not a usable token) and
  `CspRngUnavailable` (returned by item (3) when `getrandom` 0.2.17's call fails, §8.1 trigger 3). The generation
  failure is therefore **not** re-spelled as `getrandom`'s own error type: the seam carries **one** error type with
  **one variant per refusal class**, which is what lets §8.2's single stderr line name the **class** it refused for.
  The hand-over failure stays the writer's own `std::io::Error` (§4.4's item (4)) and is **not** a variant here, so
  `P-IM-48`'s *"no second home"* discipline is unchanged by the second variant.
  **What the error's own surfaces may carry (pinned, so §7.4's never-logged rule is not weakened):** the enum is a
  set of **unit variants**, so it carries **no** token bytes, **no** length (it does not name the expected length either), **no**
  presented value and **no** path; it may derive `Debug` and implement `Display` **for the bin's refusal line only**
  (§8.2) — a deliberate, narrow exception to §7.4's *"no `Debug`/`Display`"* rule, which governs the **token type's own**
  surface and is **unchanged by it** (the exception covers a value that cannot contain token material, and the bin's
  line must render it) — and **neither spelling may name the token or its length**. `TransportAuthError` is therefore
  **not** an escape hatch out of `AuthToken`, and `AuthToken` itself keeps §7.4's no-`Debug`/no-`Display`/
  no-serialization surface verbatim.
  **The rejected alternative, with its cost (the infallible-constructor reading — REJECTED, and named as rejected; kept
  as this unit's dated record, and **distinguished from the FALLIBLE constructor AUTH-R3-2 adds as the seam's item (2)**
  (per §0's SEAM-ITEM NUMBERS pin; the round-2/round-3 writing that numbered it "(6)" is that time's record):
  an infallible constructor cannot express the unusable case at all, while a fallible one does — so R3-2's item is **not**
  this refusal revisited):**
  keep the bare-`Router` return and make the **non-empty token a constructor-time invariant** (`AuthToken::new(bytes)
  -> Result<AuthToken, …>`, i.e. an infallible *wrapper* over a fallible *token constructor*), then **re-home §8.1's
  trigger 1 to that constructor**. **Cost:** it splits one guard across **two** items and gives the wrapper a
  pre-condition it cannot check (a wrapper handed *any* `AuthToken` would then be total **only by trusting a caller** —
  and the caller on the OFF/ON test path is a **test**, so the seam could not refuse at all), while the trigger's home
  (**"the auth-ON path refuses an unusable declaration"**) would live in a constructor the ON path does not call; and it
  would put the "unusable" state in a *type-level* arm whose evidence the red set reads from a different function than
  the one it wraps. **The pinned reading keeps the guard where the refusal happens:** the seam **returns** on an unusable
  token rather than **wrapping** it.

  **The seam's item (2) — the fallible, lib-visible token constructor (AUTH-R3-2, adjudicated; the ordinal here is
  §0's SEAM-ITEM NUMBERS pin's, AUTH-R5-1: the round-2/round-3-time *"SIXTH item — the fallible constructor"* spelling
  is that time's record and is kept only at §0/§16).** The wrapper's
  trigger-1 input must be **constructible** by the party that asserts the refusal, and before this remand **no pinned
  item could produce an unusable token**: `AuthToken` is opaque, the generator is its only source and returns the
  canonical `32` bytes, and the paragraph above **rejected** — with its cost — the *infallible* non-empty-constructor
  reading. In force the seam carries **one** constructor, spelled exactly so:

  ```rust
  // src/auth.rs — the seam's item (2): lib-visible, re-exported at the crate root (same F11 precedent)
  pub fn try_from_declared_bytes(bytes: &[u8]) -> Result<AuthToken, TransportAuthError>
  ```

  **Its semantics, pinned:** called with **`32`** bytes ⇒ `Ok(AuthToken)` wrapping them; called with an **empty slice** or
  a slice whose length is **not `32`** ⇒ `Err(TransportAuthError::UnusableToken)` — the same **one** variant the wrapper's
  signature names, because the refusal is one refusal (a declaration that is not a usable token), not two (§8.1's
  trigger 1). It returns **no** `Option`, no `panic` and no partially-built token, and it **does not** mint entropy: the bytes are
  the **declaration's** own, so the OS-CSPRNG claim (§7.1) is untouched by it **and the generator remains the only
  source of *generated* tokens** (§7.1, `P-IM-47`). **Its two callers, both named so the count is checkable:** (i) the
  **generator** calls it **internally**, so a generated token is by construction a valid `AuthToken` and there is still
  **exactly ONE generation site** (the `getrandom` call, in `src/auth.rs`); and (ii) a **`cargo test` target**, which
  constructs the empty / short-slice input **directly** — the only way trigger 1's input exists at all.
  **How it differs from the REJECTED reading, stated explicitly so the two are not confused:** the rejected item was an
  **INFALLIBLE** constructor (`AuthToken::new(bytes) -> AuthToken`, non-emptiness made a *type-level* invariant), which
  **cannot express** an unusable declaration at all — it is the exact reason its rejection stays a dated record. This
  item is **FALLIBLE**: it *does* express the unusable case, as a value (`Err(UnusableToken)`) a test can name, which is
  what `P-IM-48`'s *"1 unusable-token arm"*, §8.2's observable and §14 item 3's *"all three arms are deterministic"*
  require. **Neither reading is the other's home — and the trigger-1 home is the CONSTRUCTOR's `Err` (AUTH-R4-1,
  adjudicated as the option that keeps this signature; the pre-remand sentence that homed it at the wrapper is
  superseded and kept as the dated record):** in force trigger 1's **home is the constructor's** `Err` return —
  `try_from_declared_bytes(bytes)` with `bytes` **empty** or **not `32`** ⇒ `Err(TransportAuthError::UnusableToken)` —
  and **that is the asserted arm**. The **wrapper's** `Err` return is a **DEFENSIVE GUARD: retained, and unreachable by
  construction on every landed path**, because the only values that can reach `wrap_with_transport_auth` are built by
  the generator (which calls item (2) internally, so a `32`-byte value is a valid `AuthToken` by construction), so no
  `cargo test` target and no spawn can present it an unusable token — the guard exists so the **type system forbids**
  handing the wrapper an unusable token, and **no red-set case may assert the wrapper's `Err` as a reachable arm**.
  The constructor is the **input path** *and* the refusal; the wrapper's arm is the **belt** to that brace, and the two
  are distinguished by which of them a case may drive (§8.1/§8.2's observable).

  …and **the bin is its one production caller**:

  ```rust
  // src/bin/gnosis_server.rs, step 14b — between `router(store)` (:1223) and `TcpListener::bind` (:1225).
  // The FIVE moves of §8.3, in order: generate → construct/validate → wrap → hand-over → bind.
  let bytes: [u8; 32] = gnosis::generate_declared_secret()?;         // move 1 — trigger 3 refuses on its Err
  let token: gnosis::AuthToken = gnosis::try_from_declared_bytes(&bytes)?; // move 2 — VALIDATE; trigger 1's
                                                                    // DRIVABLE refusal is THIS `Err` (§8.1). This
                                                                    // binding is the value MOVE 3 hands over — the
                                                                    // wrapper takes `token` BY VALUE and `AuthToken`
                                                                    // is not `Clone` (§7.4), so it is consumed here
                                                                    // and is NOT reused by the hand-over below.
  let app: axum::Router = match gnosis::wrap_with_transport_auth(router(store), token) { // move 3
      Ok(app) => app,
      // DEFENSIVE GUARD — retained, UNREACHABLE by construction on every landed path (§8.1, AUTH-R4-1):
      // `token` came from the constructor, so no red-set case may assert this arm as reachable. It exists so the
      // type system forbids passing an unusable token, and it refuses before the bind all the same.
      Err(_e) => { eprintln!("gnosis-server: the transport token is unusable"); std::process::exit(1) }
  };
  // move 4 — the hand-over, AFTER the wrap succeeded: no token line is written before the wrap succeeds,
  // and the refusal (move 2's `Err`) precedes both this write and the bind. The frame's value is RE-DERIVED
  // here from the SAME declared `bytes` through the SAME constructor — the wrap consumed the move-3 binding,
  // and a second derivation is the only shape that hands the helper a value without `Clone` on `AuthToken`.
  let token: gnosis::AuthToken = gnosis::try_from_declared_bytes(&bytes)?; // the hand-over's own derived value
  gnosis::write_secret_line(&mut std::io::stdout(), &token)?;        // move 5 — the bind, below (:1225)
  ```

  ***(AUTH GREEN-STAGE FIX, 2026-09-22 — §4.4's snippet cannot compile: `AuthToken` is not `Clone` and the wrapper
  consumes it, so the single binding the pre-fix block printed (`let token = try_from_declared_bytes(&bytes)?;` …
  `wrap_with_transport_auth(router(store), token)` … `write_secret_line(&mut std::io::stdout(), &token)?`) was MOVED
  into move 3 and could not be borrowed again at move 4 — a compile error, not a style point. *(Disclosed by the
  Implementer at this unit's green pass and confirmed against the landed bytes before this correction was written.)*
  The landed bin instead
  keeps the FIVE-move order and every pinned clause by RE-DERIVING the frame's value from the SAME declared bytes
  through the SAME constructor at the hand-over step, which is what the block above prints; the pre-fix snippet is the
  dated record it is superseded by.)***

  **The in-force reading, stated once so no later reader re-derives the shape from the snippet (AUTH GREEN-STAGE FIX,
  2026-09-22):** **the declared bytes are the single source** — `let bytes = gnosis::generate_declared_secret()?;` is
  the move-1 binding, and nothing else is generated, read from the environment, or carried in from another site (§7.1);
  **the frame's value is derived through the same constructor at the hand-over step** — move 4 calls
  `gnosis::try_from_declared_bytes(&bytes)` on **those same bytes**, so the value the helper is handed is constructed
  by item (2) exactly as move 2's value was, and the hand-over step performs no generation of its own; **the FIVE-move
  ordering invariant is unchanged** — `generate → construct/validate → wrap → hand-over → bind`, with **no token byte
  written before the wrap succeeds** and the refusal (the constructor's `Err`) preceding the hand-over and the bind;
  and **there is still exactly ONE generation site** (item (3), `src/auth.rs`, §7.1) **and exactly ONE encode site**
  (the hand-over line, §7.2/§7.3) — the re-derivation adds a **second construction**, never a second token source, a
  second `getrandom` site or a second encode site. **Consequence for the bin's source text, stated so the sweep is
  read correctly (§13.1 `P-IM-44`'s textual-order limb, AUTH-R4-3):** `try_from_declared_bytes` now appears **TWICE**
  in the bin — the **first** occurrence is move 2's validation (the one the textual-order sweep positions between
  `generate_declared_secret` and `wrap_with_transport_auth`), and the **second** is move 4's re-derivation, which lands
  **after** the wrap and **before** `write_secret_line`. A clause that reads *"the constructor appears exactly once in
  the bin"* is therefore **superseded**: the in-force count is **exactly once BEFORE the wrap** (and, equivalently, the
  sweep positions the **first** occurrence), with the second occurrence required to sit after the wrap. The needle list
  and its **order** are otherwise unmoved: `generate_declared_secret` → `try_from_declared_bytes` (first occurrence) →
  `wrap_with_transport_auth` → `write_secret_line` → `TcpListener::bind`, bind last, no token-line write before the
  wrap.

  ***(D-43 ORDER AMENDMENT, 2026-12-14 — THE HAND-OVER IS EMITTED FIRST.)*** The ordering above is the pre-D-43
  reading and is kept as the dated record. The transport-token handshake is **liveness-critical**: a consumer that
  cannot read the token cannot serve at all, while a boot that later refuses can still print its one-line stderr
  diagnostic and exit non-zero. Measured on the consumer's tree, a configured and reachable provider blocked the
  handshake entirely (no token in 25 s) because `/api/tags`, the width embed and R-3's two-embed probe all ran
  **before** the frame. **In force the boot's order is:** `generate → construct/validate → hand-over (write + flush)
  → provider probe / width measurement / R-3 usability probe → store open → boot wiring + D-41 comparison → layer
  installation (wrap) → bind`. The token's single generation site and the encoding site are unchanged; because the
  router needs the store, the wrap remains the layer's **one** installation site and the wrap's value is re-derived
  from the SAME declared bytes **after** the hand-over (so `try_from_declared_bytes` still appears twice — the first
  occurrence before the hand-over, the second after it and before the wrap). **Failure semantics:** an auth-stage
  refusal (trigger 3 at generation, trigger 1 at the first construction, trigger 2 at the write) still emits **no**
  token line; a **post-hand-over** refusal (a store-open refusal) still prints exactly one
  `gnosis-server: ` stderr line and exits `1` **before the bind**, and the already-emitted token line is the
  **documented consequence** of the amended order — the consumer discards it. A provider that is unreachable or
  unusable still settles `Degraded` and serves, as before (a provider observation is not a boot refusal). §8.3's D-43
  marker is this amendment's contract home and restates the rationale; §8.2's `stdout` cell is amended with it.

  **The bin's call shape is pinned as the `match` above (AUTH-R2-1):** one `match` on the wrapper's one call, whose
  `Ok` arm is the **only** router `axum::serve` receives and whose `Err` arm **refuses before the bind** — so the
  **five-move** ordering invariant `generate → construct/validate → wrap → hand-over → bind` (§8.1/§8.3; the
  four-move spelling `generation → wrap → hand-over → bind` is the round-3-time record AUTH-R4-1 supersedes, kept at
  §8.1/§8.3) stays true **with the wrap where it is**: the constructor's refusal (move 2) and the generator's
  (move 1) both happen **before** the hand-over write, no token byte reaches stdout unless the wrap succeeded, and
  every refusal happens **before** the bind — and the wrap is evaluated
  **after** generation **and after the constructor's validation**, its refusal happens **before** the bind, and (as
  pinned above) the hand-over write lands **after** a successful wrap, so no token byte reaches stdout on a refused
  boot. A `?`-equivalent (`let app = …?` inside an `fn main() -> …` that maps the error to the same one-line refusal)
  satisfies the same clauses; what
  the sweep counts is the **call**, not the syntactic arm. *(A `match`/`?` does not loosen `P-IM-44`'s "outermost
  call site" limb: the call's **result** is what the serve receives, and the wrapper is still applied **outside** every
  `.route()` call — see that row's observable, which pins this exact shape.)*

  ***(D-43, 2026-12-14 — this paragraph's `generate → construct/validate → wrap → hand-over → bind` is the pre-D-43
  record. In force the hand-over precedes the wrap and the store open, and the wrap's value is re-derived from the same
  declared bytes after the hand-over; the `match` call shape, the layer's ONE installation site and the
  "no listener on a refusing boot" clause are unchanged. §8.3's D-43 marker is the authority.)***

  **Why the spelling is pinnable:** `axum = "0.7"` is a **normal (non-optional, non-bin-gated) dependency**
  (`Cargo.toml:20-22` — it sits in `[dependencies]`, carries no `optional = true` and no feature gate, and the
  manifest's own comment scopes it *"to the `bin`"* only as an intent statement, not as a Cargo condition), so a
  **lib** item and a **test** target may both name `axum::Router`. The wrapper is **total in the sense that every input
  pair has a defined outcome** — `Ok(wrapped router)` on a usable token, `Err(TransportAuthError::UnusableToken)` on an
  unusable one (the **DEFENSIVE GUARD** arm, unreachable on every landed path — the only inputs are the constructor's
  outputs and the generator's, §8.1/AUTH-R4-1) — it admits **no** third outcome (never a panic, never a
  partially-wrapped router, never an unwrapped passthrough) — it reads no
  environment, and on success it returns a router: it neither builds nor owns the route set.
- **The lib-level ON/OFF matrices quantify over a TEST-OWNED router, stated so it is reproducible (F-4).** Because
  the wrapper needs a router to wrap and the test cannot reach the bin's handlers, the on-path probe **builds its own
  router in the test**, from lib-visible data plus stub handlers:
  1. read `gnosis::route_bijection()` — the lib-visible **21** `(verb, path)` rows *(**`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — **`22` in force**)* (`src/lib.rs:54` re-exports it);
  2. register every row on one `axum::Router` by dispatching on the row's verb (`"GET"` ⇒ `.route(p, get(stub))`,
     `"POST"` ⇒ `.route(p, post(stub))`, `"DELETE"` ⇒ `.route(p, delete(stub))`) — the paths are already in axum's
     `:param` syntax, so they register verbatim;
  3. the stub handler is a **fixed non-`401` responder** (e.g. `200` with a constant empty-JSON body) whose only
     contract role is *"the layer admitted this request"* — it reads no store and fabricates no engine state;
  4. wrap with `gnosis::wrap_with_transport_auth(router, token)` — the wrapper is **fallible**, so the test's own setup
     unwraps the `Ok` arm (a test-owned **usable** token by construction, §7.1) and only the ON matrix's
     **unusable-token arm** reads the `Err` (§13.1 `P-IM-48`).
  The **OFF** leg is the same 21-row router *(→ **22**-row*; same STALE-FIGURE MARKER, 2026-09-27) with **no** wrap (equivalently, the lib's default path); the **ON** leg
  is the wrapped one. **This re-scopes the claim honestly:** the lib-level rows assert *"the layer function does X to
  a router holding all 21 rows"* *(→ **22***), and the *"the bin's own router is wrapped, outermost, once"* half is
  **licensed by the source-text sweep over the bin** (§13.1 `P-IM-44`'s third limb) — the two halves together are
  what the pre-remand text tried to get from one constructor.
- **The OFF limb's scope, stated in one clause so it is not over-read (AUTH-R2-5).** The **OFF half of the ON/OFF
  matrices asserts a property of the TEST-OWNED router only** — it is, and can only be, the tautology *"an unwrapped
  router is not wrapped"*, because the lib exposes **no** OFF entry point (there is nothing to switch off, above) and
  the **bin always wraps** (§8.3). The **lib-level hermeticity claim is not carried by that limb**; it is **`P-TP-6`'s
  unchanged `RT(1)` witness** (`tests/props_gnosis_server.rs:11027-11056`, §2.3), which is what actually falsifies *"a
  new configuration read appeared"* — and it needs **no edit**, because the unit adds no read (measured: §2.3's closed
  set stays **FIVE**). **Consequence for the red set:** the OFF matrix is a **regression guard on the seam's
  non-interference**, not evidence of hermeticity, and no row may be read as claiming the latter from it — so the two
  readings stay **one clause each, one home each** (`P-IM-48`'s OFF-default matrix for behaviour; `P-TP-6`'s witness
  for the absence of reads).
- **Nothing in this unit reads or sets the process environment.** The token source takes no input; the hand-over
  writes to a caller-supplied writer. So the lib default is hermetic **by construction**, and `RT(1)`'s counts are
  untouched (§2.3).
- **`P-SM-12`'s seeding is the ONE place the test-owned router is not all-stub (F-4).** The exempt route's body
  must be the **real `HealthReport` render**, so `P-SM-12`'s router registers `/engine/status` to a **real
  handler** that renders `(StatusCode::OK, Json(health(&status)))` from a **lib-visible** `HealthReport`
  (`gnosis::wire::status::health` is reachable through the lib's own `pub use self::wire::status` re-export at
  `src/lib.rs:49`, and `gnosis::HealthReport` at `:50`; the bin's `engine_status_handler` calls the same fn) built
  over the **seeded** store's own status — and the other **20** rows to the
  stub of the bullet above. The **no-content predicate** is then asserted on the **real** shape, and *"no content"*
  is asserted against a **non-empty** store (the §13.1 `P-SM-12` observable's own requirement, unchanged by this
  remand): the corpus is seeded through the **lib API**, because the test's stub rows do not write anything. A
  test-owned router that stubbed `/engine/status` as well would assert the predicate against **its own stub
  text** — a tautology — and is **forbidden** for this row.

### 4.5 The exempt route and its **no-store-content** assertion

**The predicate, in terms of the landed surface (§2.6):** for `GET /engine/status` with **no** token, the response is
`200` with `Content-Type: application/json` and a body whose **top-level key set is exactly eight** —
`{schemaVersion, idFormat, state, version, subsystems, lastError, durability, ontology}` — where `subsystems` has exactly the
**six** `bool` keys `{store, graph, lexical, vector, embedding, reranker}`, and where **no value in the body is
derived from store content**: `schemaVersion` is a constant, `idFormat` is a frozen literal, `state` is one of four
variant names, `version` is the crate-version literal, the six flags are booleans, `lastError` is `null` or one of the
three fixed diagnostic literals, `durability` is one of three literals, and `ontology` is the registry's
version/validity/count summary (O5, §6.5 — schema metadata, never corpus content). **The assertion is negative and enumerable:** the
body contains **no** document id, wiki id, node id, edge, fact key, community id, journal/`seq` value, revision
number, cursor value, file path, token byte, or any substring of the token.

**The length claim, restated (F-18).** The pinned property is: **the body carries no content-derived
variable-length data.** The body's byte length is **not** a function of literals alone — it varies with the **state
variant** (`Ready`/`Starting`/`Degraded`/`Unavailable` name different lengths), with the **six boolean** renders, and
with `lastError` (`null` versus the one fixed diagnostic literal — two distinct lengths). What the contract forbids
is the part that would make the surface a leak: **no document id, `seq`, revision, cursor, path, or any other
store-derived string may enter the body**, because any such value is attacker-influenceable length or content
(a corpus-size oracle at minimum). So the red set asserts **"the length set is finite and content-free"** — the
reachable lengths are those of the seven fixed keys' combinations — and **never** asserts a single fixed byte count,
which would be false of the landed `HealthReport`. **Why the assertion is load-bearing:** the exemption is the *only*
unauthenticated read on the engine, so it must be provably incapable of serving content; a status surface that grew a
content-bearing key would silently become an unauthenticated data leak.

### 4.6 The token's presentation (the header grammar, pinned)

- The header is **`Authorization`** (case-insensitive name per HTTP; the layer reads the header map, not a
  case-sensitive string match).
- Its value is **`Bearer <token>`** — the scheme token **case-insensitively matched** (`Bearer`, `bearer`, `BEARER`),
  followed by **exactly one** space and then the token. *(The scheme is matched case-insensitively because RFC 7235
  makes it so, and because a client library that lower-cases the scheme is not an attacker; the token itself is
  **case-sensitive** — it is lower-case hex by §7.2.)*
- **Exactly one** `Authorization` header value is required. **Multiple** values (repeated headers) ⇒ the
  unauthenticated outcome — the layer does not pick one.
- A **missing** header, an **empty** value, a **whitespace-only** value, a **scheme-only** value (`Bearer`), a
  **non-`Bearer`** scheme (e.g. `Basic …`), a value with **two or more** spaces, a value with **trailing whitespace**,
  a **token of the wrong length**, a **token with an upper-case character**, and a **well-formed but wrong** token —
  **all ten are the same outcome**, byte-identical (§5.1) — **and the repeated-header case above is the ELEVENTH
  form of the same outcome (AUTH-R4-7), which is why §5.1/§5.2/`P-IM-45` quantify over eleven, not ten**. **There is no distinct "missing" outcome** — that
  distinction is an **oracle** (it would tell an unauthenticated caller whether the engine has auth enabled, and let
  it probe).
- **No other header** is consulted. Specifically, the layer must **not** honour a query parameter, a cookie, a body
  field or a custom header as a token carrier — those would be a second home and a second grammar.

---

## 5. The unauthenticated outcome, and the transport code

### 5.1 The outcome, byte-pinned

| aspect | pinned value |
| --- | --- |
| status | **`401`** |
| `Content-Type` | **`application/json` — exactly** (no `charset` parameter; the F15 / §5.5 rule, `decode_error_response`'s own precedent) |
| body | `{"code":"unauthenticated","message":"<detail>"}`, **non-envelope-wrapped**, key set/order **`code`, then `message`** (the one shared shape of the transport bodies) |
| `message` | **FREE renderer detail text — the red set must NOT assert its wording** (the `resync_required`/G4 precedent, `u4-cursor-paged-reads.md` §3.9 G4). **Its *shape* is constrained** (§5.2) |
| envelope? | **never** — the envelope is a request/response contract of the decoded routes, and an unauthenticated request carries no decoded anything |
| `WWW-Authenticate` | **MUST NOT** be emitted (the presence of a challenge would be a probe for "auth is on") |
| **byte-identity across failures** | **∀ two requests that both fail the layer (the ELEVEN presentation failures of §4.6 included — the ten forms of its list plus the repeated-header form, AUTH-R4-7), the three pinned bytes — status, `Content-Type`, body — are BYTE-IDENTICAL.** This is the anti-oracle requirement: a client must not be able to distinguish "missing" from "wrong" from "malformed" (the gate record, `:23`: *"a missing/empty header yields the SAME `401` as a wrong one — no distinct 'missing' outcome (that distinction is an oracle)"*) |
| side effects | **none.** No store read, no store write, no journal entry, no state change, no `last_error`, no log line carrying the token, no counter exposed on any surface. The response is produced **before** any handler executes |
| retries | the layer retries **nothing** and falls back to **nothing**; the request is answered once |

### 5.2 The `message`'s constraint (so byte-identity is achievable and checkable)

Because §5.1 requires byte-identity, the **one** `message` value the layer emits is a **single fixed literal**, and
the contract pins the **rule** and the **rejected alternative** rather than a wording:

- **The pinned rule:** the layer's message is **one constant string**, identical for every failed
  request, and it **does not contain** the presented header value, the presented token (or any substring of it),
  the boot's token (or any substring of it), the token's length, the request path, the request method, or the reason
  the comparison failed. The literal itself is the Implementer's to spell; the red set asserts **equality across the
  **eleven failure forms** and asserts the **absence** of the forbidden contents, so an Implementer may re-word it without
  amending this file (the G4 precedent).
- **The rejected alternative, with its cost:** a **per-failure-class message** (e.g. `"missing authorization header"`
  vs `"invalid token"`) would make the body *self-describing* and thus a **complete authentication oracle**: an
  unauthenticated caller could distinguish "auth is on and I sent nothing" from "auth is on and I sent a wrong token"
  from "auth is off" (in the last case it receives the route's own answer). It would also leak the token's expected
  length if the message mentioned it. **Cost of the pinned rule:** an operator debugging a client sees only a generic
  message and must consult the client side; that cost is accepted, because the engine-side alternative is an oracle.
- **The `code` is the pinned discriminable token**, and it is the only one: `"unauthenticated"`.

### 5.3 The transport code, and what "sixth"/"seventh" count

**Pinned spelling and membership:**

| # | code | status | producer |
| --- | --- | --- | --- |
| 6 | **`unauthenticated`** | **401** | the layer's own renderer — in force a **lib-visible** fn in **`src/auth.rs`** (beside the layer it is the layer's own, §6.1 row 1; `P-TP-10`'s one-site count is over the lib), emitting §5.1's three bytes and reusing the **body shape** and the **media type** of the shared renderer |

***(AUTH REMAND ROUND 3, 2026-09-22 — AUTH-R3-1, adjudicated: the `401` body is rendered **in the lib**. The layer is
the lib's wrapper, and a `[[bin]]`-private renderer is **unreachable from the lib**, so the pre-remand reading — a
bin-private renderer beside `resync_required_response` — is **superseded** and kept as the dated record: it would have
left either a **dead bin fn** (two `"unauthenticated"` literals, which is exactly what `P-TP-10`'s one-site invariant
forbids) or a lib matrix with no assertable renderer. In force there is **one** rendering site, in `src/auth.rs`, and
the bin has **no** renderer for this code — its `resync_required_response` (`:521-533`) stays the pre-existing,
unrelated transport code it always was. Corrected at §5.3 (this row), §6.1 row 1, §6.1 row 2, §6.2 row 1, §12 item 8,
§14 item 2, §15's `src/`-cell element list, and `P-TP-10`'s *"produced by exactly one site"* needle.***)***

- **`unauthenticated` joins the §5.5 closed set as its SIXTH code table row (the family), and is the SEVENTH
  transport spelling in the tree**, with source cell *"the transport authentication layer (not a `DecodeError`)"* —
  i.e. the table is extended by one row whose producing site is named as the layer, **not** as a `DecodeError`
  variant. **The family's in-force size is stated ONCE, here:** the **§5.5 family** is the five `DecodeError`-sourced
  codes plus this one = **6** (§15's own cell), while the **tree** carries **7** transport spellings (§2.4, and the
  enumeration below). §2.4's borrowed `A2` phrasing (*"**5** codes, whose one renderer is NEW-2"*) is the
  **pre-`AUTH`** count and is kept there as its dated record; a red set must not read it as in force.
  **The three alternatives, each rejected with its cost:**
  - **(i) a new `DecodeError` variant (e.g. `DecodeError::Unauthenticated`)** — **REJECTED**: it would change the
    decode domain, break `request_decode_status`'s exhaustive match (`src/server.rs:56-67`), make `P-TP-3`'s
    *"exactly the same 5 inputs"* symmetry clause false, and require touching every five-variant enumerator **for an
    outcome the decoder never produces** (the layer runs before any envelope is parsed). Cost avoided: the whole
    decode-domain set.
  - **(ii) a §11 23rd row** — **REJECTED by the gate record** (`:22`): it drags `code_table()`, `wire_code()`,
    `server_status`, `from_wire`, the goldens, the 22-total test and the enumerators. Cost avoided: seven-plus
    surfaces and the closing of a set the user's durability fold only just reopened once.
  - **(iii) reusing an existing transport code** (e.g. `invalid_envelope` at `400`, or `resync_required` at `400`) —
    **REJECTED**: it would give an unauthenticated caller the same bytes as a **malformed request**, and — worse — it
    would let a caller treat `401`-class refusal as "retry with a fixed envelope", i.e. the wrong remedy, and it
    would couple the auth outcome to the pagination-refusal vocabulary. **Cost accepted by the pinned reading:** one
    new code spelling in a set that gains no `StoreError` and no decode variant, and one new disjointness row.
- **The counting criterion (pinned so "seventh" reproduces from its own terms, and restated so a THIRD PARTY
  reproduces it — F-10).** The criterion is: **count the transport-code SPELLINGS outside the §11 map** — i.e. the
  distinct wire-code string literals a transport renderer can emit and that `StoreError::from_wire` does not
  resolve. Enumerated (instrument: a `src/` sweep for each spelling as a string literal):

  | # | spelling (outside the §11 map) | its home | how it is produced |
  | --- | --- | --- | --- |
  | 1 | `"invalid_json"` | `src/wire/query.rs:342` | `request_decode_code`'s first arm |
  | 2 | `"invalid_envelope"` | `src/wire/query.rs:343` | `request_decode_code`'s second arm |
  | 3 | `"unsupported_schema_version"` | `src/wire/query.rs:344` | `request_decode_code`'s third arm |
  | 4 | `"unknown_id_format"` | `src/wire/query.rs:345` | `request_decode_code`'s fourth arm |
  | 5 | `"unknown_method"` | `src/wire/query.rs:346` | `request_decode_code`'s fifth arm |
  | 6 | `"resync_required"` | `src/bin/gnosis_server.rs:523` | `resync_required_response`'s own literal (`U4`) |
  | 7 | `"unauthenticated"` | the layer's own renderer | **this unit** |

  `5 + 1 + 1 = 7` ✔ — and the same enumeration reads as the two moves this unit owns: **`5 ⇒ 6`** inside the **§5.5
  family** (its six codes are items **1–5** plus item **7**; item **6** is *adjacent* to the §5.5 table but **not in
  it**, §2.4) and **`6 ⇒ 7`** tree-wide (`6` pre-existing + this unit's one).
- **The criterion the reader must NOT use, and why (F-10).** A *"count the producers"* rule — *"how many functions
  render a transport body?"* — yields **`3`**, not `7`: the five decode codes share **one** producer
  (`request_decode_code`), `resync_required` has **one**, and the layer's renderer is **one**, i.e.
  `1 + 1 + 1 = 3` producing **sites**. The pre-remand heading *"count the transport-code producers"* is therefore
  **superseded**; the criterion is the **spelling** count, stated above with its enumerated instrument. *(Both
  readings were printed pre-remand; only the spelling count reproduces `7`, and the pair-disjointness arithmetic
  below is the reason it is the load-bearing one: the claim is about **vocabulary entries**, not about call sites.)*
- **Why no response-side `DecodeError` variant can inflate this count (F-10).** `DecodeError` carries **ten**
  variants (`src/wire/decode.rs:10-32`: the five request-decode ones plus `UnknownType`, `MissingTrace`,
  `UnknownCode`, `EventTypeMismatch`, `ValidationFailed`). The **five non-request variants are
  response/SSE-side** and `request_decode_code` returns **`None`** for all of them — they have **no wire
  spelling at all**, so they are neither a transport code nor a candidate one. Concretely: **`UnknownType`,
  `MissingTrace`, `UnknownCode`, `EventTypeMismatch` and `ValidationFailed` appear nowhere as a
  `"code"` string in `src/`** (instrument: a sweep for each of the five spellings as a string literal returns
  **no** hit). The count is therefore over **`10 − 5 = 5`** decodable variants plus the two hand-rendered literals,
  and a later unit that adds a response-side variant cannot move it. *(This is the same reason §1's "no new
  `DecodeError` variant" rule is cheap to keep: the response side has no vocabulary to grow.)*
- **Disjointness (the clause that must be re-run):** `∀` of the **seven** transport codes,
  `StoreError::from_wire(code, Some(msg)) == None`, against the **22**-row §11 map — **`7 × 22 = 154` pairs**, of
  which this unit's new pairs are **`1 × 22 = 22`**. The landed precedent is asserted in `u4g23`
  (`tests/blind_u4_cursor_paged_reads_greens.rs:1788-1814`: `resync_required` plus the five, each `None`, and an
  existing §11 row still `Some`) — and that test's **five-code array is one of the edit-targets** (§6 item 6).
- **The status is not a §11 status.** No §11-mapped outcome renders `401`: `server_status`'s **22** arms are
  `404/404/400/409/409/409/422/503/502/502/422/409/503/503/503/503/500/500/500/404/500/503` (§2.4's table is the
  transport side; `src/server.rs:19-49` is this one) — **`401` appears in none of them**, which is what makes the
  new status a genuinely new transport outcome and not a re-rendering of an engine error.

  ***(AUTH REMAND ROUND 1, 2026-09-22 — N-1: the pre-remand print of this arm list was
  `404/400/409/409/409/422/503/502/502/422/409/503/503/503/503/500/500/500/404/500/503` — **21** entries *(**→ 22**, the STALE-FIGURE MARKER of §2.2; the new row's `POST`-only registration makes its wrong-verb probe `405`***) for a
  **22**-arm match, i.e. it dropped one `404`, because `server_status` carries **three** `404` arms
  (`DocumentNotFound`, `WikiNotFound`, `CommunityNotFound`; `src/server.rs:22-23`/`:41`) while the pre-remand text
  printed two. The corrected list above is the in-force one; the count instrument is the match's own arms, read
  in order, and the **load-bearing "no `401`" claim survives** the correction unchanged — which is precisely why
  the list must be printed in full rather than summarised.***

---

## 6. The same-unit edit list (named so the TestWriter and the Implementer cannot miss it)

### 6.1 `src/` — production

| # | file | the edit |
| --- | --- | --- |
| 1 | **`src/auth.rs` (NEW module)** + `src/lib.rs` | the **new public lib seam — SIX items** (§13.1 `P-IM-48`): the token type (`AuthToken`), the **fallible constructor** `pub fn try_from_declared_bytes(bytes: &[u8]) -> Result<AuthToken, TransportAuthError>` (**AUTH-R3-2** — lib-visible, re-exported with the rest, and the **input path** that makes trigger 1's unusable token constructible from a `cargo test` target), the CSPRNG generation (fallible, `getrandom 0.2.17`'s real API, §7.1) — **spelled and lib-visible as item (3), `pub fn `generate_declared_secret() -> Result<[u8; 32], TransportAuthError>`** (the byte type is the type-level `[u8; 32]`; its `Err` is the trigger-3 class, §8.1) — the hand-over helper — **spelled and lib-visible as item (4), `pub fn `write_secret_line<W: std::io::Write>(writer: &mut W, token: &AuthToken) -> Result<(), std::io::Error>`**, whose writer parameter and error channel are **named** (the writer's own `std::io::Error`, propagated, never re-spelled) — the constant-time comparator (**item (5), module-private by design**) and the **router WRAP** — one module, one home, re-exported at the crate root under the F11-seam precedent. **This cell is also the `401` renderer's home (AUTH-R3-1):** the layer's own renderer is a **lib-visible** fn here, emitting §5.1's three bytes (`401` + `application/json` exactly + the §5.1 body shape) — the lib's wrapper cannot call a `[[bin]]`-private fn, and the bin therefore carries **no** renderer for this code (§6.1 row 2); **it is the layer's own implementation and belongs to the wrapper item below, so it is not an entry point of its own — the count stays SIX**. **The wrap is the ONE entry point, and it is FALLIBLE (AUTH-R2-1): `pub fn wrap_with_transport_auth(app: axum::Router, token: AuthToken) -> Result<axum::Router, TransportAuthError>`** — and its signature names the **`src/`-visible error type** `pub enum TransportAuthError { UnusableToken, CspRngUnavailable }` (§4.4): the seam's only error channel — `UnusableToken` is **trigger 1's** variant and `CspRngUnavailable` is **trigger 3's** (§8.1), and the **drivable** trigger-1 refusal is the **constructor's** `Err`, with the wrapper's own `Err` return the **DEFENSIVE GUARD** (AUTH-R4-1). **The six, counted (AUTH-R2-3 + AUTH-R3-2 + AUTH-R4-2/R4-4):** `AuthToken` · **the fallible constructor `try_from_declared_bytes` (2)** · **the generator `generate_declared_secret` (3)** · **the hand-over helper `write_secret_line` (4)** · the comparator (5) · the wrapper (6) — **plus** the error type, which is **part of the constructor's, the generator's and the wrapper's own signatures** rather than a seventh entry point (it is a variant set with **one variant per refusal class**, named in this cell because the seam's Rust spelling cannot be complete without it). **The ordinal collision the round-4 pass found is closed by this cell's own numbering:** the canonical numbers are the six printed here and at §0's SEAM-ITEM NUMBERS marker, §13.1 `P-IM-48` and §15's seam row — so this cell's error-type clause names the **constructor** and the **wrapper** in words rather than as *"items 5/6"*, **the seam's constructor is numbered (2) and the wrapper (6) wherever an ordinal is used of them (§0's pin, AUTH-R5-1: §4.4's item block prints *"item (2): the fallible, lib-visible constructor"* and *"item (6): the ONE wrapper entry point"*), and the round-2-time spelling that numbered the wrapper (5) and the constructor (6) now appears ONLY as the dated record at §0** (so *"item (6)"* denotes the wrapper everywhere in force, and no cell pairs the constructor with (6) unlabelled). The lib assembles **no** route set and registers **nothing**; `axum` is already a normal `[dependencies]` entry (`Cargo.toml:20-22`), so the lib target may name `axum::Router` |
| 2 | `src/bin/gnosis_server.rs` | (a) **nothing renderer-shaped (AUTH-R3-1): the bin has NO renderer for `unauthenticated`** — the `401` body is rendered in the lib beside the layer (§6.1 row 1), because the layer is the lib's wrapper and cannot call a `[[bin]]`-private fn; the bin's own `resync_required_response` (`:521-533`) stays the pre-existing, unrelated transport code it already was. *(The pre-remand reading — a new bin-private renderer beside it — is superseded and kept as the dated record at §5.3/§12 item 8/§14 item 2.)*; (b) the **step-14b block** in `main()`, in the **five-move** order `generate` → `construct/validate` → **`wrap`** → **`hand-over`** → `bind` (§8.3, AUTH-R4-1 — the four-move spelling this cell printed before round 4 is the dated record): one token generated by **calling the LIB's generator — `src/auth.rs` is the only generation site** (the bin calls `gnosis::generate_declared_secret()`; it does not call `getrandom` itself, so no second `getrandom` site and no second token source appears, §7.1/`P-IM-47`; the generator's `Err` arm is the third fail-closed trigger, §8.1), **then the bytes VALIDATED through the lib's fallible constructor `gnosis::try_from_declared_bytes(&bytes)`** — whose `Err(TransportAuthError::UnusableToken)` is **trigger 1's drivable home (AUTH-R4-1)** — then the router wrapped through the **fallible** lib seam, then the hand-over write + flush through `gnosis::write_secret_line` **before** the bind, and the fail-closed exit (§8) — **one home each, no second site**. **The hand-over's argument is a SECOND derivation from the SAME declared bytes (AUTH GREEN-STAGE FIX, 2026-09-22 — §4.4's block):** the wrap consumes the first `AuthToken` and the type is **not** `Clone` (§7.4), so the hand-over calls `gnosis::try_from_declared_bytes(&bytes)` again and hands that value on — **one generation site, one encode site and one token source are untouched**; what this cell's source text now carries is `gnosis::try_from_declared_bytes` **twice** (once **before** the wrap — the occurrence the ordering sweep positions — and once **after** it, before `write_secret_line`). The wrap's call shape is pinned as `let app: axum::Router = match gnosis::wrap_with_transport_auth(router(store), token) { Ok(app) => app, Err(_e) => <one stderr line on the fixed marker + exit(1), BEFORE the bind> };` (**AUTH-R2-1**: the `Err` arm is a **DEFENSIVE GUARD — retained, unreachable by construction** (§8.1/AUTH-R4-1), asserted by the source-text sweep as a **call shape**, never as a live refusal; the **constructor's** `Err` is the reachable trigger-1 refusal; a `?`-equivalent satisfies the same clauses, §4.4); **(c) the bin is the wrapper's ONE production caller**, and the wrapper call is the expression whose **`Ok` result** the `axum::serve` at `:1228` receives (the layer is **outermost**, not applied inside `fn router`) — §13.1 `P-IM-44`'s source-text sweep asserts this exact shape in the bin's own text |
| 3 | `src/bin/gnosis_server.rs` (doc cells) | the `parse_port`-region config-read comment set and `RT(1)`'s own wording stay **five**; the module doc (`:1-10`, *"the shell owns bind/auth/TLS policy"*) and the `dispatch` doc (`:128-132`, *"engine-side RBAC enforcement is a PACKAGE item"*) are **reconciled with the new boundary** (the engine now authenticates the transport; policy stays shell-side) |
| 4 | `Cargo.toml` | **one** manifest line: `getrandom = "0.2"` (§7.1) — the disclosure, no feature change, no version move |
| 5 | `src/server.rs` | **no change** — `route_bijection()` stays **21** rows *(**`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — **`22` in force**; the *no auth row* obligation is unmoved)* and gains no auth row; this row exists in the list so the *absence* is an obligation a red set can assert |

### 6.2 `tests/` — the edit-targets, the spawn helpers and the new targets

| # | target | the edit |
| --- | --- | --- |
| 1 | **`tests/auth_transport_conformance.rs` (NEW)** *(**`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — **`NON_EXEMPT_ROWS` `20 ⇒ 21`** and **`ROUTER_ROUTE_CALLS` `18 ⇒ 19`** by the unit's operator-only `POST /engine/maintenance` row; in force `tests/props_auth.rs:443`/`:446` and `tests/auth_transport_conformance.rs:179`/`:185` carry the moved pair, and the target's fixed-count sites move with §8.3 N4/N5/N6)* | the on-path probe: the **20** non-exempt rows *(**`21`** in force)* × (`401` token-less, `200` with the token) + the **exempt** route's no-content assertion (§4.5) + the **eleven** presentation failures' byte-identity (the ten of §4.6 **plus** the repeated-header form, AUTH-R4-7) + the comparator probe (§4.3). **Built over the TEST-OWNED router** (§4.4): `route_bijection()`'s 21 rows registered with stub handlers + the real `health`-render for `/engine/status`, then wrapped by `gnosis::wrap_with_transport_auth` — the test cannot reach the bin's handlers, and §13.1 `P-IM-44`'s bin-side half is the source-text sweep. **The `401` bytes this target asserts are rendered by the LIB's renderer (AUTH-R3-1)** — the same fn the wrapper calls in the bin, so the matrix asserts the landed renderer and not a test-local one; the bin's `resync_required_response` is unrelated and is asserted nowhere here |
| 2 | **`tests/props_auth.rs` (NEW)** | §13's **7** register rows + the **9th** budget-discipline witness |
| 3 | **`tests/blind_auth_transport_greens.rs` (NEW)** | the blind set (§12 item 4) |
| 4 | `tests/blind_u2_query_post_greens.rs:174` | `fn transport_codes() -> [&'static str; 5]` ⇒ the **sixth family** code `"unauthenticated"`: **1 compile obligation** (the array type) |
| 5 | `tests/blind_u2_query_post_greens.rs:1467-1541` | the disjointness corpus: the sixth code asserted absent from the §11 map (a new leg in the same test; **no existing assertion moves**). **This is the STRING-space corpus** (`transport_codes()` is `[&'static str; N]`), which is why it can take the sixth member at all — unlike rows 6/8 below |
| 6 | `tests/dd1_durable_store_conformance.rs:1453-1482` | **RE-DERIVED (F-5): the typed domain is UNCHANGED at 5 and the array is NOT edited.** Its `transport` binding is a **typed `DecodeError` array** (`:1465-1471`, five `gnosis::wire::decode::DecodeError` values) whose `:1472` assertion is `transport.len() == 5`, and a typed array **cannot take a plain-string code** (`"unauthenticated"` is not a `DecodeError` value — §1's own rule). In force this row's edit is: (a) **no array change and no `5 ⇒ 6`**, (b) a **new adjacent leg** asserting the *negative that pins the family* — `request_decode_code(&DecodeError::… )`/`request_decode_status` stay total on exactly those **5** inputs, and the sixth *spelling* is asserted to be **outside the decoder's domain entirely** (`request_decode_code` returns `None` for **no** variant, i.e. the domain did not grow) — so the property the row exists for (*"the transport family is not a `DecodeError`"*) is **strengthened**, not weakened. **1 new leg, 0 array edits** |
| 7 | `tests/props_a2.rs:1365-1394` | `transport_codes.len() != 5` **⇒ `!= 6`** + the array gains the sixth member, with the row's own *"the transport-code set is FIVE codes"* message re-worded — **1 assertion + 1 array literal** (string-space corpus: it can take the member) |
| 8 | `tests/props_dd1.rs:1857`/`:1953-1977` | **RE-DERIVED (F-5): the typed array at `:1963-1969` is NOT edited** (five `DecodeError` values, consumed at `:1970-1977` by `request_decode_status`). Its doc line at `:1953` (*"disjointness from the five transport codes"*) is **re-worded to the spelling-space statement** (*"the five request-decode codes stay mapped; the sixth transport **spelling** is not a `DecodeError`"*), and the **new leg** asserts what this typed corpus can carry: the five remain `Some`-mapped (`status.is_none()` ⇒ counterexample, unchanged) and the **decoder domain did not grow** — the sixth spelling's absence from the §11 map is asserted in the **string-space** rows (5/6/9/10), not here. **1 doc-line edit + 1 new leg, 0 array edits**. ***(DOC-REVIEW gate, gates 7+8 CONSOLIDATED, 2026-09-27 — VERIFIED IN FORCE, and this cell's `file:line` citations are re-pointed: the typed corpus is **unedited at five** and its doc line now reads the spelling-space statement — measured at `tests/props_dd1.rs:1856-1861` (the doc comment, *"the sixth transport **spelling** (`unauthenticated`, rendered by the transport-authentication layer, §AUTH … §5.3/§6.2 row 8) is **not** a `DecodeError`"*), with the five-value typed array at `:1974-1980` and the new adjacent leg's *"no other transport spelling is one"* assertion at `:1989-2016`. The cell's own `:1857`/`:1953-1977`/`:1963-1969`/`:1970-1977` spellings are the pre-landing record — **the AUTH landing shifted this file's block**, so those numbers no longer resolve to the clauses they name; the clause names and the bounded-pattern readings above are the anchors.***)*** |
| 9 | `tests/blind_u4_cursor_paged_reads_greens.rs:1796-1808` | the five-code loop's comment/doc line (*"the five existing request-decode transport codes"*) and the corpus: the sixth code joins it — **1 array literal (+ its doc line)** |
| 10 | `tests/wire_conformance.rs:1857-1870` | the disjointness loop over the transport codes: the sixth code joins the corpus — **1 array literal** |
| 11 | `tests/props_gnosis_server.rs` **`u2_p_tp_3_transport_code_total`** | **UNCHANGED** — its `in_domain` corpus is `DecodeError`-shaped and `unauthenticated` is **not** a `DecodeError` (§1), so `P-TP-3`'s domain is untouched (this row is an *assertion that nothing here moves*, listed so a red set does not edit it). **This is the row that makes rows 6 and 8's re-derivation mandatory rather than optional:** the same `DecodeError`-typed corpus shape lives in three files, and `P-TP-3`'s untouched-ness is the contract reason the other two cannot take a string member |
| 12 | the **spawn sites** (§2.7 — **16** sites over **10** files, **11** helper-resident + **5** inline; **DOC-REVIEW gate, gate 7+8 CONSOLIDATED, 2026-09-27 — the in-force census is `17` sites over `11` files, the blind set's own driver `tests/blind_auth_transport_greens.rs:679` being the 17th; the `16`/`10` here is the spec-pass record, kept verbatim, and §2.7's dated marker is that correction's home**) | each must: (a) **stop discarding OR inheriting stdout** — pin `.stdout(Stdio::piped())` (this covers **both** the **7** `Stdio::null()` sites and the **9** that pin no stdout at all), (b) **read exactly one framed line** and take it as the token, (c) attach `Authorization: Bearer <token>` to **every** request except `/engine/status` — and it must keep polling `/engine/status` as its readiness gate (the exempt route, §4.2 step 1) so the ordering is race-free. **The five inline spawns in `blind_dd1_*` (spec-pass citations `:1729`/`:1763`/`:1785`/`:1831`/`:1891`; this pass's reading of that file is `:1767`/`:1802`/`:1825`/`:1872`/`:1935`) are inside `#[tokio::test]` bodies and cannot inherit a helper's fix**.***(DOC-REVIEW gate, gate 7+8 CONSOLIDATED, 2026-09-27 — THE OBLIGATION OF THIS ROW IS DISCHARGED ON ALL **17** BIN-TARGET SITES (the `16` above is the spec-pass count; the 17th is the blind set's own driver), measured by source text: **13** test files carry the `gnosis-server: transport token: ` frame prefix and read one framed line, no bin-target site pins `.stdout(Stdio::null())` any longer, and every non-exempt request path in those targets carries the token — exercised against the enforcing bin by the full suite, whose failures at the gate-5 pass were only the blind set's three docs-side REDs. The superseded `16/10` census is kept verbatim as the spec-pass record, and §2.7's dated marker is this correction's home.***)*** | **This row also carries the ORDERING instrument (AUTH-R4-3):** the source-text sweep over the bin (§13.1 `P-IM-44`'s limb (c)) asserts the **textual order** of `generate_declared_secret`, `try_from_declared_bytes`, `wrap_with_transport_auth`, `write_secret_line` and `TcpListener::bind` — the five-move order of §8.3, with the bind last and no token-line write before the wrap — so the spawn sites' read rule and the boot's order are asserted by one instrument |
| 13 | `tests/gnosis_server_e2e.rs` | the same spawn-site edits as row 12 **plus** the **`401`-class additions**: a token-less probe on each of the five classes ⇒ `401`; the same probe with the token ⇒ the route's own answer; and the exempt route's token-less `200` |
| 14 | the **§5.5 sixth-column sweeps** (the gate record's *"the 6th-column sweeps"*) | the `6 §5.5-family codes × 22 §11 codes = 132` pairwise disjointness corpus, expressed **once** in the new conformance target and **re-derived** (not copied) in the blind set (and the **tree-wide** form, `7 × 22 = 154`, in the row that asserts it, §13.1 `P-TP-10`). **Per §13.1 note 2's executed-count convention these are priced as ONE case per sweep, with the per-pair comparisons inside the case** — the *"132"* and *"154"* are **sub-check** counts, not executed-case counts |
| 15 | **the row-1 target-path correction (AUTH GREEN-STAGE FIX, 2026-09-22 — GATE-5 BLIND-SET FIX, `RED-3`; `autg35`)** — **not an edit-target: a DATED RECORD of a naming correction** | **Row 1's `(NEW)` target is `tests/auth_transport_conformance.rs`**, not the **superseded spelling this cell pinned** — `tests/gnosis_server_transport_auth_conformance.rs` — which the blind set's `autg35` measured as **absent**; the landed name is the one **`Cargo.toml`'s own `AUTH` block** carries (`Cargo.toml:207`/`:221` — *"the two targets (`tests/auth_transport_conformance.rs`, `tests/props_auth.rs`) now run in the default `cargo test`"*). **The target exists** and is one of the **two** landed new targets, so **no figure moves**: the `3` new targets, the `7` count/corpus edit-targets, the `16` spawn sites over `10` files and the `53 ⇒ 56` arithmetic (§12 item 6: `53 + 2 = 55` ✔ at the green pass, `55 + 1 = 56` ✔ when the blind target lands) are unmoved. The superseded spelling is kept verbatim as this pass's dated record. **This row is counted as none of §6.2's classes** (it is neither a count/corpus edit-target nor a spawn site), so the `7` of rows 4–10 and the `3` of rows 1–3 stand |
**The red set's size, derived element-wise from its own terms:** **rows 4–10 are 7 edit-targets**, consisting of
**4 array-literal edits** — **row 4's** array **type** grows (`[&'static str; 5] ⇒ […; 6]`, a **compile-level
count obligation**) and **rows 7, 9, 10's** string-space arrays each gain the sixth spelling — **plus 1 corpus leg
that adds no array and moves no existing assertion** (**row 5's**, in the same string space), **plus 2 re-derived
legs-with-doc-line edits** (**rows 6 and 8**, which by F-5 keep their typed arrays at **5** and gain a **new
adjacent leg** asserting the decoder domain did **not** grow). **Stated once so no reader has to add it up:** rows
4–10 = `4 + 1 + 2 = 7` ✔ count/corpus edit-targets, and **no `transport.len() 5 ⇒ 6` assertion survives** (the two
typed-array rows hold it at **5** by construction, §6.2 rows 6/8); the **three new targets** of rows 1–3 are
**new files, not edits**. Plus **row 12's 16 spawn sites across 10 files** and **row 13's** additions. **The
`tests/` edit list is therefore:** **`3` new targets + `7` count/corpus edit-targets + `16` spawn sites over `10`
files + `1` e2e target**; and the **`src/`** list is **`1` new module + `1` lib re-export cell + `1` bin cell (the
step-14b block) + `1` doc-comment set + `1` manifest line + `1` non-change pin** — six file-cells, read verbatim off
§15's `src/`-cell row, which is that number's ONE home (**AUTH-R3-1 moved the `401` renderer into the lib**, so the
bin's step-14b cell no longer carries a renderer and the lib's file-cell does: **the total stays `6`**).

**And the table's own row count, stated so the `15` rows and the counts do not have to be reconciled (AUTH GREEN-STAGE FIX, 2026-09-22 — GATE-5 BLIND-SET FIX, `RED-3`):** §6.2 now carries **15** row-entries, of which **`14` are the edit-target entries this list prices** (rows 1–3 = the three new targets; rows 4–10 = the seven count/corpus edit-targets; row 11 = the *unchanged* `P-TP-3` assertion; row 12 = the 16 spawn sites; row 13 = the e2e target; row 14 = the §5.5 sixth-column sweeps) **and row 15 is a DATED RECORD of row 1's path correction — not an edit-target, and counted by none of the classes above**, so the `3 + 7 + 16-sites/10-files + 1` edit list and every census are unmoved by it.

**The same six cells, element-wise (AUTH-R3-7 — §1 item 8 reproduces THIS list and nothing else):** (**1**) `src/auth.rs`
(row 1: the six-item seam **including the `401` renderer**, AUTH-R3-1/R3-2), (**2**) `src/lib.rs` (row 1's second file:
the crate-root re-export), (**3**) the bin's **step-14b cell** (row 2: the generator call, the fallible wrap, the
hand-over and the fail-closed exit — **no renderer**), (**4**) the bin's **doc-comment set** (row 3), (**5**) the
**`Cargo.toml`** line (row 4) — those five are the edits — and (**6**) the **`src/server.rs` non-change pin** (row 5).

**The `src/`-cell census, pinned ONCE (AUTH-R2-2): `src/` = 6 cells (5 edits + 1 non-change pin)** — the five edits
being §6.1's rows **1** (the new `src/auth.rs` module — the six-item seam **with the `401` renderer**, AUTH-R3-1/R3-2), **2** (the bin's
step-14b cell: the generator call, the fallible wrap, the hand-over, the refusal — **one cell, and after AUTH-R3-1 no renderer in it**), **3** (the bin's doc-comment
set) and **4** (the `Cargo.toml` line) — `4` edit cells from §6.1's own rows 1–4 — **+ 1** because §6.1's **row 1
spans two files** (`src/auth.rs` + `src/lib.rs`), and this file prices each named file-cell in that row's obligation
separately, giving **5 edits**, **+ 1 pin** (§6.1 row 5's `src/server.rs` no-change pin) = **6**. **Stated the way a
reader can check line-by-line: §6.1 has FIVE row-entries (4 edits + 1 pin), and the 4 edit entries name FIVE distinct
`src/`/manifest file-cells** (`src/auth.rs` and `src/lib.rs` in row 1, the step-14b bin edit in row 2, the doc set in
row 3, the manifest in row 4) **⇒ 5 edits + 1 pin = 6 cells.** **This is the number in force, and it is printed here
only as a pointer:** the one **home** of the figure is **§15's `src/`-cell row** (*"`src/` = **6** cells (5 edits + 1
non-change pin)"*), §1 item 8 reads it, and §12 item 1 repeats it as a pointer — so the round-1 text's **three**
printings of one six-row list (*"4 `src/`/manifest cells + 1 non-change pin"* / *"1 new module + 2 bin cells + 1
doc-comment set + 1 manifest line + 1 non-change pin"* / *"5 + 1 pin"*) are **superseded**, and no reader has to
reconcile them.

***(AUTH REMAND ROUND 1, 2026-09-22 — F-5/F-7/F-2 knock-on: the pre-remand text read *"6 array-literal edits …
plus 1 executed count/leg edit (`transport.len()` `5 ⇒ 6`) … i.e. `6 + 1 = 7`"* and *"row 12's 12 spawn-helper
sites"*. Both are superseded by the derivation above, whose own terms are the corrected ones: the `transport.len()`
`5 ⇒ 6` edit **cannot exist** in the two typed-array rows (F-5), so the seven-target total is re-derived as
`4 + 1 + 2`, not `6 + 1`; and the spawn scope is **16 sites / 10 files**, not 12 helpers (F-2). The count **7**
happens to survive both corrections, so §15's "7 count/corpus edit-targets" cell does not move; its **own terms**
do, and they are the ones printed here.***)***

### 6.3 `docs/` — the ten cells

***(AUTH REMAND ROUND 1, 2026-09-22 — F-11/N-6/F-15/N-5: this table was **nine** cells with a **duplicated `8`**;
it now carries **ten**, renumbered **1–10**, with row **`1b` folded into cell 1** as its own sub-clause (so the
numbering and the count agree) and the **N-6 census cell** added as cell 10. The **F-15 consumer-adoption ask** is a
clause inside **cell 8**, not a new cell, and is printed after the table. §15's `docs/`-cells figure moves
**`9 ⇒ 10`**.***)***

| # | cell | the edit |
| --- | --- | --- |
| 1 | `docs/specs/p2-gnosis-server.md` **§5.5** | the code table gains the **sixth family row** (`unauthenticated`, 401, source = the auth layer), and the **disjointness clause** (`:1572` *"for each of the five"*, whose dated note at `:1576` quantifies the claim over **`22×5`** pairs — and whose second half at `:1574-1577` reads *"no transport code is added by the fold"*) is re-stated over the **tree's `7`** codes / **`154`** pairs, with **both counts named**: the clause's own quantifier is re-scoped from **`5`** ⇒ **`7`** (the *tree's* spelling set), while the **table's own row count** moves **`5` ⇒ `6`** (the *family*). ***(AUTH REMAND ROUND 1, 2026-09-22 — F-11/N-7 disambiguation: the two counts are NOT the same number and the amendment must not print one where the other belongs. `6` = the §5.5 family (five decode-sourced codes + `unauthenticated`). `7` = the tree's transport spellings (`6` + `resync_required`). The **disjointness clause** quantifies over the **`7`** (it asserts absence from the §11 map for *every transport code*, and `resync_required` is a transport code that is not in the table) — `7 × 22 = 154`. The **table** gains **`1`** row ⇒ **`6`**. A reader who prints `6 × 22 = 132` for the clause understates it by 22 pairs, and a reader who prints `7` for the table overstates the table by one row.***)*** |
| 1b | **the same cell's SECOND half — the `DecodeError`-variant column and the "total over the same domain" rule (F-11, the missing edit)** | **sub-clause of cell 1: the amendment must reconcile the table's KEY with the new row, or the landing contradicts itself.** §5.5's table is keyed by `DecodeError` variant — its first column's header is `` `DecodeError` variant (`src/wire/decode.rs`) `` — and the sixth row's code is produced by a site that is **not a `DecodeError`** (§1, §5.3). The required edit, in terms: (i) the sixth row's variant cell reads **`— (not a DecodeError)`** with the same *"never rendered as a request-decode body"*-class note the table's `any other` row carries, plus the explicit sentence *"this row is emitted by the transport-authentication layer, which runs before any envelope is parsed; it is not a decoder outcome"*; and (ii) the **status rule** at `:1555-1560` — *"the code mapping MUST be **total over the same domain** as `request_decode_status` (**the 5 request-decode variants**) and `None` outside it, so a status and a code are always defined together"* — is **re-stated to keep its domain at exactly `5`** and to say in one clause that the sixth row is **outside** that domain: *"the NEW-2 mapping and `request_decode_code` remain total over the **five** request-decode variants and `None` outside them; the table's sixth row is a transport code with **no** `DecodeError` variant and does **not** enlarge that domain."* **Without this half the landed §5.5 would simultaneously carry a six-row table and a five-variant totality rule with nothing saying which governs the mapping — which is the contradiction it exists to prevent.** **NOT a separate cell** (it homes inside cell 1's own subsection; §15's `docs/` count is **10**, cells 1–10). |
| 2 | `docs/specs/p2-gnosis-server.md` **§7.2 (NEW-2)** and **§9.5.1 `P-TP-3`** | a dated marker recording that **NEW-2's domain is unchanged** (the layer's outcome reuses the *body shape*, not the decode path) and that `P-TP-3`'s corpus is untouched — **and the marker must state the `P-TP-3`-extension divergence explicitly** (F-13): `AUTH` considered extending `P-TP-3`'s in-domain corpus to a sixth member and **rejected it** (a `DecodeError`-shaped corpus cannot carry a plain-string code; §1, §6.2 rows 6/8), so `AUTH` extends **no** `P-TP-3` corpus and the `P-TP-3`-extension the gate record anticipated is **not** part of this unit's landing — recorded here as a dated residual, not left silent (§14 item 13) |
| 3 | `docs/specs/p2-gnosis-server.md` **§5.2 / §4 region** | the route-table clauses record that a **middleware layer is not a route row** (the table stays **21** *— **`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27: **`22` in force**, and *a middleware layer is not a route row* remains the clause's claim*) |
| 4 | `docs/specs/p2-gnosis-server-live-pending-battery.md` **§3.6** | the **`R-L10`** row (§9.2) + the row-count reconciliation **`SIX ⇒ SEVEN`** (§9.3) |
| 5 | `docs/specs/engine-wire-contract.md` — a **new §14.5** | the **6-clause consumer appendix** (§10), in the §14.3/§14.4 form |
| 6 | `docs/decisions.md` | the **new ACTIVE row `GNOSIS-ENGINE-TRANSPORT-AUTH`** + a **dated in-place marker on `GNOSIS-RBAC-EDIT-ENFORCEMENT`** (`:126` — the row exists and is ACTIVE; the marker is an **amendment, never a deletion**), stating that the row is **amended as to the transport/residual half only**: the **authorization-gate ruling itself** (*"RBAC edit-authority enforcement lives in the SHELL; the engine holds no authority mapping; the shell's deny is the enforcement"*) is **UNCHANGED and re-affirmed**, and only its **residual-risk sentence** (*"the engine's mutating methods are callable by any process that can reach the loopback port directly"*) is narrowed — after `AUTH` a caller must present the boot's token to reach any non-exempt route — with the **new boundary text** ***"transport authentication → ENGINE; policy authorization stays SHELL"***. ***(AUTH REMAND ROUND 1, 2026-09-22 — N-5: the pre-remand wording *"the RBAC row (superseded)"* is superseded; the row is not superseded, it is amended on one half.***)*** |
| 7 | `docs/specs/durable-store-spec.md` **§5.4.A item 9 / R-2 (`:1625`)** | its **revisit-trigger text** (which names the loopback-only residue and the *"caller-aware decorator"* mitigation) is **amended in the same pass**, because `AUTH` is exactly the mitigation class that row's trigger contemplated |
| 8 | `docs/HANDOFF.md` **§8-RBAC rows (`:82`, `:91`)** | the two RBAC rows' *"the authorization gate at the access boundary → SHELL"* framing gains the **transport-authentication** half; the **canonical-spec reconcile** (`gnosis.md`) is **an upstream ask via this row only** — `gnosis.md` is never edited by this repo |
| 9 | `docs/defects.md` **the CLOSED RBAC row (`:75`)** | the same trigger/residue text as cell 7 — the **fourth home** of the same class (`durable-store-spec.md` §5.4.A item 9 names all four: `docs/decisions.md`, the register row, `docs/HANDOFF.md`, `docs/defects.md`), so **one pass must move all four** or three records keep asserting the old boundary |
| 10 | `docs/specs/gnosis-async-authority-review.md` **`:151`** | **the FOURTH home of a STALE LIVE-CENSUS claim (N-6).** That row's cell reads, in force: *"U4 has **no live row** today: §3.6 carries `R-L4` (U6, `:137`) and `R-L5`/`R-L6`/`R-L7` (D-D1, `:202-204`) and is explicitly scoped to those **four** (`:193-197`) … so §3.6's counts read: FOUR rows in the main table + `R-L4` = **FIVE** rows total"* — a **pre-`A2`** census. `A2` moved it to **SIX** (§9.3's superseded text, verbatim in this file) and `AUTH` moves it to **`SIX ⇒ SEVEN`**. This cell records the obligation: the row gains a **dated in-place annotation** naming both later moves (its own `FIVE` kept as its dated record), so the same pass that lands §9.3 leaves **no** document asserting `FIVE`. **The other three homes of the same class are §9.3's own two edits (`p2-gnosis-server-live-pending-battery.md` §3.6's row and its ROW-COUNT RECONCILIATION paragraph) plus this file's §9.3 — hence "the fourth home".** |

***(AUTH REMAND ROUND 1, 2026-09-22 — F-15: a NINTH `docs/` obligation, the CONSUMER-ADOPTION cell, lands on the
§8-RBAC rows' own cell (cell 8), whose two halves are then `(a)` the RBAC/transport framing and `(b)` the consumer's
adoption ask.*** The second half reads, on `docs/HANDOFF.md` **`:99`** (the A1/A2 precedent row — the row that in
force carries *"ADOPT `docs/specs/engine-wire-contract.md` §14.3; AUTHOR YOUR OWN SHELL-SIDE SPEC"* and, additively,
*"ADOPT §14.3 **AND §14.4**"*):***

> **ADOPT `docs/specs/engine-wire-contract.md` §14.5** — the `AUTH` consumer appendix (the 6 clauses of §10): read
> the hand-over line and treat the token as opaque, present `Authorization: Bearer <token>` on every request except
> `GET /engine/status`, replace `EventSource` with a header-carrying fetch reader on both SSE paths, surface a `401`
> as a handshake failure (never a silent degradation), keep the `401`/`EngineUnavailable`/local-fallback distinction,
> and keep the authority↔caller mapping shell-side.

**The edit's shape: an `ADDITIVE` clause, not a rewrite** — exactly the `A2` precedent's form at `:99` (*"DOC REVIEW
gate (`A2`) — ADDITIVE, THE SECOND ADOPTION CLAUSE"*). It adds no `docs/` cell (the count stays **10**, §15; the `9`
this marker printed until round 5 was the **pre-F-11** count and is kept only as that record — AUTH-R5-4) because
it homes inside cell 8's row; it is listed here so the sweep cannot miss it. It is **not** an engine-side test
obligation: §14 item 6 stands (the consumer's half has no engine-side proof).***

---

## 7. The secret's lifecycle

### 7.1 Generation (the CSPRNG source and the manifest disclosure)

- **The canonical shape is `32` bytes** (`[u8; 32]`), sampled from a **cryptographic** source, **once per boot
  process**.
- **The source: `getrandom` (`0.2`), pinned as a direct dependency — the manifest disclosure this unit owes** (§6.1
  row 4). **The seam item that carries the call is pinned by name, spelling and visibility (AUTH-R4-2):** `src/auth.rs`
  item (3) is `pub fn generate_declared_secret() -> Result<[u8; 32], TransportAuthError>` — **lib-visible, re-exported
  at the crate root** (the bin calls it, §6.1 row 2(b); a test draws two tokens through it, §7.5; `P-IM-47`'s terms
  name both), returning the **32 bytes as a type-level `[u8; 32]`** so the canonical shape below is the function's
  return type rather than a convention; its `Err` is `TransportAuthError::CspRngUnavailable` (trigger 3, §8.1) and its
  single internal caller of item (2) is what keeps **exactly one** generation site. **The module-private spelling is
  the REJECTED reading** and its cost is the three cells above (§4.4's visibility rule). **Measured (§2.8): already in the graph at `0.2.17`** (via `ring` → `reqwest`/`rustls`), so the direct line
  resolves to the **same locked version** and adds **no source** — what it adds is that a transitive-only crate
  becomes **addressable** and appears in the manifest, which is the disclosure the gate record asked for
  (`:20`: *"the `getrandom`-class dependency must be **re-verified and priced as a `Cargo.toml` disclosure**"*) and
  the change-analysis re-confirmed (correction 6: *"`getrandom 0.2.17` **is already in the graph** … no new source,
  but a manifest line and a transitive-only crate becoming addressable"*).
- **The API, pinned to the locked version's real surface (F-3).** `getrandom **0.2.17**` exposes, at the crate root,
  `pub fn getrandom(dest: &mut [u8]) -> Result<(), Error>` — **it is FALLIBLE, and it has no `fill`**: the
  `fill`/`fill_uninit` spellings belong to **`0.4.3`** (`getrandom-0.4.3/src/lib.rs:87`/`:118`), the other locked
  version, which this unit does **not** take. (Instrument: the two locked crate sources in the local registry; the
  `0.2.17` signature is at `getrandom-0.2.17/src/lib.rs:370`, the sibling `getrandom_uninit` at `:400`.) The pinned
  call shape is therefore `getrandom::getrandom(&mut bytes[..])?`-style — a `Result` the caller **must** handle —
  and **NOT** the infallible `fill` call the pre-remand text assumed.
- **Trigger 3 — the `Err` arm is a fail-closed trigger (F-3).** Because the call is fallible, a **generation
  failure** joins §8.1's trigger list as its **third** member: on `Err`, the boot **refuses to serve before the
  bind** — **one** stderr line beginning with the fixed `gnosis-server: ` marker, naming the failure class,
  carrying **no token material at all** (there is none to carry), and **no** second stderr line. This is what keeps
  §8.2's *"exactly ONE stderr line / no second line"* rule and §8.1's determinism claim **true** rather than
  aspirational: an unhandled `Err` would either panic (a second, differently-framed stderr stream and a non-`1`
  exit) or silently proceed with an all-zero buffer (a **predictable** token — the one failure mode a transport
  secret cannot have).
- **The rejected alternative for the `Err` arm, with its cost — `.expect(...)`/`panic!`.** **REJECTED:** a panicking
  generator aborts through the panic hook, which writes its **own** multi-line stderr output **in addition to** the
  contract's one line, exits with the panic path's code rather than the pinned `1`, and gives the operator a
  backtrace instead of the failure class §8.2 pins. Its cost is exactly the two rules §8.2 exists to hold. *(A
  third spelling — `unwrap_or_default()`, i.e. an all-zero token on `Err` — is not even a candidate: it is
  fail-**open** in the strictest sense, and is named here only so no reader proposes it as a "simpler" arm.)*
- **The rejected alternatives, each with its cost:**
  - **A std-only source** (e.g. hashing `SystemTime` + `Instant` + `RandomState` entropy, or the address of a stack
    value) — **REJECTED**: `RandomState` yields **no extractable bytes** and tokio's `RngSeed` is a **non-cryptographic
    xorshift** (correction 6's own measurements), so a std-only construction is either **impossible** or
    **non-cryptographic**; a per-boot transport secret that a local attacker can predict is not a secret, and the
    unit would ship a security claim it cannot support. **Cost of the pinned reading:** one manifest line.
  - **A `getrandom`-version bump to `0.4`** (also in the graph, via `tempfile`) — **REJECTED**: it would make the
    direct line resolve to a **second** version and is gratuitous; `0.2` is what the TLS path already locks.
  - **A higher-level RNG crate (`rand`)** — **REJECTED**: it is not in the graph, so it would add sources, and the
    unit needs exactly 32 bytes with no distribution work.
- **The generation's fallibility is HANDLED, not claimed away** (F-3): the `getrandom` `0.2.17` call inside item (3)
  `pub fn generate_declared_secret() -> Result<[u8; 32], TransportAuthError>` returns a
  `Result`, and its `Err` arm is the **third fail-closed trigger** (above, and §8.1). What is total is the
  **post-generation** path: once 32 bytes exist, the encoding and the frame are total. **The generated bytes still
  pass through item (2)** — the generator calls `try_from_declared_bytes` internally, so a token produced by
  generation satisfies the constructor by construction and there is **exactly ONE** generation site (§4.4, `P-IM-47`).
  **A boot therefore has exactly one of two outcomes** — a token exists (and §8.2's stderr rule has nothing to say) or
  it does not (and §8.2's refusal fires, with **no** second stderr line, which is why the panic alternative is
  refused).

### 7.2 Encoding

- **Lower-case hexadecimal, `2` characters per byte, exactly `64` characters, no `0x` prefix, no padding, no
  separators, no trailing newline inside the token.** Chosen because hex is **dependency-free** (a `write!`/lookup
  over the nibbles) and is **transcription-safe** in a header.
- **The rejected alternatives:** base64/base64url — needs a crate or hand-rolled codec (cost: code with no
  countervailing benefit, plus `+`/`/` characters that need care in headers); **raw bytes** — cannot ride a single
  ASCII line and cannot be logged/pasted safely even for the (already-forbidden) copy case; **upper-case hex** —
  would make the token case-insensitive-dependent in a scheme where the token is case-sensitive (§4.6), i.e. it
  would invite a normalize-and-compare step the constant-time rule does not want.
- **The token is 32 random bytes ⇒ 64 hex characters**: `32 × 2 = 64` ✔.
- **The seam item that writes the frame is pinned by name, spelling, writer type and error channel (AUTH-R4-2):**
  item (4) is `pub fn write_secret_line<W: std::io::Write>(writer: &mut W, token: &AuthToken) -> Result<(),
  std::io::Error>` — **lib-visible**, and the writer/error types are **named** rather than left to the implementer:
  the writer is any `std::io::Write` (so a `Vec<u8>` capture buffer and a deliberately failing writer are both
  spellable, `P-IM-47`'s two limbs), and the error is the **writer's own** `std::io::Error`, **propagated** — never
  re-spelled as a `TransportAuthError` variant (§4.4) and never swallowed. **Its failing-writer arm is trigger 2**
  (§8.1), and its `Ok` is the write **and** the flush of §7.3's frame.

### 7.3 The one-line frame (decided here; the gate record left it under-pinned)

- **Frame:** `gnosis-server: transport token: <64 lower-case hex characters>` followed by **exactly one** `\n`, written
  to **stdout** and **flushed** before the bind is attempted. The prefix is **fixed** (it is a constant in the lib
  seam, not assembled per boot) and the token is the **only** variable part.
- **Why a labelled frame, and not a bare token line:** the spawned bin writes **other** stdout output
  (`eprintln!` is stderr, but nothing forbids a future stdout line), and a test helper must be able to identify the
  token line **without** consuming a wrong line first; a fixed prefix makes the line self-identifying and makes the
  consumer's read rule mechanical (scan for the prefix; take the remainder). **The rejected alternative — a BARE
  token line — is cheaper to parse but orders the consumer's read before every other stdout consumer**, so any later
  unit that adds a stdout diagnostic would silently break every spawn helper; the chosen frame fails loudly instead.
  **Cost of the pinned reading:** the consumer must know one prefix string (given in §10 clause 1), and the frame is
  one more literal in the source text.
- **The consumer's rule:** the token is **all 64 characters after the prefix**, compared as **opaque** data. The
  consumer must **not** trim, case-fold, decode or re-encode it, and must **not** log it.
- **Not on stderr, ever.** The refusal line (§8) is on stderr and must **not** carry the token; the hand-over is on
  stdout and carries nothing else.

### 7.4 The residence and never-logged rules (all pinned as invariants, not as intentions)

- **Process memory only.** The token exists in the boot process's memory; it is **never** written to a file, a socket,
  a log, a store, a journal, a wire response, a status surface, an error message, a panic message or a test
  artifact — the **one** exception in the whole system being the single hand-over line of §7.3, which is its
  transmission.
- **Never echoed.** No response body, header, error message, status field or SSE frame may contain the token or any
  **substring** of it (including a prefix of it — a prefix echo is an oracle), and the token must not be derived from
  or written into any wire-visible value.
- **Never persisted, never serialized.** The token type has **no** `serde` implementation, **no** `Debug`/
  `Display`/`LowerHex` surface that prints the bytes, and **no** `Clone` that would mint a second live copy. The only
  ways out of the type are the hand-over line and the constant-time comparison. *(The one permitted affordance is a
  `len()`/comparison-internal read; the type does not expose its bytes as a slice to other modules.)*
- **Regenerated every boot; a prior boot's token is dead.** There is **no** token inheritance, **no** reuse, **no**
  "stable across restarts" mode, and **no** way for an operator to pin one. A token from a previous process **fails**
  every request on a new process, and the contract states the consequence for the consumer: a restarted engine
  **requires a new hand-over** (§10 clauses 1 and 4).
- **Rotation is per boot only.** There is no in-process rotation, no expiry timer, and no re-issue over the wire;
  a consumer that wants a new token restarts the engine (and must re-read the line).

### 7.5 "Two generations differ" — how the obligation is discharged (F-17, decided here)

`P-IM-47`'s second limb asserts that **∀ two generations, the values differ**. That is a claim about a **random
draw**, and the contract states **which instrument carries it**, because the two available instruments are not
equivalent:

- **CHOSEN — the PROBABILISTIC reading, with its numbers stated.** The obligation is discharged by a test that
  draws **two** tokens through the public generator and asserts inequality, with the contract stating the error
  probability so the red set is honest about what it does **not** prove: an implementation that draws from a
  **256-bit** space (`32` bytes) collides with probability **`2⁻²⁵⁶`** per pair — i.e. the assertion is a
  **detector for a dead or constant generator**, not a proof of entropy. **What it cannot catch** (disclosed, in the
  spirit of §4.3's probe disclosure): a generator that is *deterministic but non-constant* — e.g. a seeded PRNG —
  would pass, and **no in-repo test can catch it either**, because the entropy source is the OS. A red set that
  claimed more than this would be certifying the wrong thing; §7.1's dependency pin (`getrandom`, the OS CSPRNG) is
  where the entropy claim actually rests, and it is a **manifest/review** claim, not a test one.
- **REJECTED — a test-only generation seam with INJECTED entropy** (`#[cfg(test)]`-visible generator taking bytes or
  a closure). **Cost:** it makes the *"the token comes from the OS CSPRNG"* claim **weaker, not stronger** — the
  seam is a second path into the type, and once present a green suite proves the seam works rather than that
  production entropy is used; it also adds the very kind of surface §7.4 forbids the type to have (a second way out
  of the type, even gated). The repo's existing test-only-seam precedent (D-D2's two test-only seams, U4's floor
  seam) is honoured **where a seam buys a deterministic assertion of a deterministic rule**; entropy is not such a
  rule, so the precedent does not reach here — and that is the reason, stated so a later reader does not "restore"
  the seam on precedent alone.
- **Also rejected, for completeness:** asserting inequality across two **spawned boots** (a live-only instrument).
  It would be `R-L10`'s, not `P-IM-47`'s, and it discharges the same claim at far higher cost while remaining
  probabilistic; `R-L10` does **not** claim it (§9.2's criteria stand unchanged).

---

## 8. The fail-closed rule, and the refusal

### 8.1 What "declared-but-unresolvable" means concretely (decided here)

The gate record pins the rule (*"declared-but-unresolvable ⇒ refuse to serve"*) but leaves the trigger's **concrete
shape** open; the contract fixes it in terms the tree can produce, so no fail-state is invented:

- **The declaration.** A boot **declares** transport authentication when it is about to enforce the layer — which, for
  the bin, is **every** boot (§8.3). The declaration is **not** a configuration read: it introduces **no** env var,
  flag or file (§2.3).
- **Trigger 1 — a declared secret that is not a usable token:** the resolved secret is **empty / zero-length** (or,
  generally, not `32` bytes before encoding). **ITS HOME IS THE CONSTRUCTOR'S `Err` (AUTH-R4-1, adjudicated):** the
  **drivable, assertable** home is `try_from_declared_bytes` handed an **empty** slice or a slice whose length is **not
  `32`** (§4.4's item (2)), which returns `Err(TransportAuthError::UnusableToken)` — and **that** is the arm a
  `cargo test` target asserts (§8.2's observable, §13.1 `P-IM-48`'s *"1 unusable-token arm"*). **THE WRAPPER'S `Err`
  RETURN IS A DEFENSIVE GUARD: retained, and UNREACHABLE BY CONSTRUCTION on every landed path** — the only values that
  can reach `wrap_with_transport_auth` are produced by the generator (which calls item (2) internally, so a generated
  token is a valid `AuthToken` by construction), so **no landed path and no red-set case may assert the wrapper's `Err`
  as a reachable arm**; the guard exists so the **type system forbids** handing the wrapper an unusable token. *(The
  **bin's** `Err => exit(1)` arm — §4.4's step-14b `match`, §6.1 row 2 — is the same guard: it is retained **because the
  wrapper's signature is fallible**, and it is **unreachable by construction**; a red set asserts the bin's call
  **shape** by source text (`P-IM-44`'s limb (c)), never the arm as a live refusal.)* *(The pre-remand text pointed
  trigger 1 at the **wrapper's** return — *"the seam's fallible return is the home"* — and is **superseded** and kept as
  the dated record, together with its two earlier spellings: the round-1 *"the lib seam's 'auth ON' constructor"*
  pointer, which the F-4 remand removed and never re-homed, and the **rejected alternative** — an infallible non-empty
  `AuthToken` constructor with trigger 1 re-homed to that constructor — priced at §4.4 as the
  **infallible-constructor reading**; **AUTH-R3-2 distinguishes them explicitly: the constructor this file pins is
  FALLIBLE and is the seam's item (2), not that rejected item, and the round-2/round-3 writing that numbered it "(6)"
  is corrected by the SEAM-ITEM NUMBERS pin (§0).**)* This is a **guard**, not a live bin path (§8.3) — the bin's
  generated token is 32 bytes by construction, so
  the arm is unreachable on a healthy boot — and it exists so the seam cannot be handed an unusable declaration.
  **AUTH-R3-2 — trigger 1's input is CONSTRUCTIBLE, and its exact path is pinned:** trigger 1's input is a **byte
  slice** that is **empty** or **not `32` bytes**, and the lib-visible way to turn such a slice into a token is the
  **fallible constructor** `pub fn try_from_declared_bytes(bytes: &[u8]) -> Result<AuthToken, TransportAuthError>`
  (§4.4) — on such a slice it returns `Err(TransportAuthError::UnusableToken)`, i.e. the construction **refuses**, and
  the arm's observable is that `Err` (`P-IM-48`'s *"1 unusable-token arm"*). **Before that remand the input path did
  not exist** (`AuthToken` opaque, the generator its only source, the infallible-constructor reading rejected at §4.4),
  so the arm — and §14 item 3's *"all three arms are deterministic"* — were unspellable from this file alone. **The
  constructor is the input path AND the refusal — one reading of trigger 1, ONE home; the wrapper's `Err` is the
  retained-but-unreachable guard, which is not a second home because no landed path can enter it (AUTH-R4-1).** Each
  refusal class keeps **one** variant (a **unit** variant set: `UnusableToken` for this refusal,
  `CspRngUnavailable` for trigger 3 — §4.4's error block). **Where it sits in the FIVE-move order (§8.3):** trigger 1
  is evaluated at the **construct/validate** step — i.e. **before** the **wrap**, **before** the hand-over write and
  **before** the bind — so a boot refused at the constructor emits **no** token line at all (§8.3), and the same holds
  for the wrapper's guard, which sits one move later and still before the write.
  **Its contract-level role:** the boot **must not** serve when it cannot name the token it
  would require, because serving in that state means either accepting everything (auth that authenticates nothing)
  or rejecting everything (a listener that cannot serve) — both are failures to be surfaced **before** the bind.
- **Trigger 2 — the hand-over could not be COMPLETED:** the stdout write or the flush failed. A token the consumer
  cannot receive is a token the consumer cannot use, so the boot must not bind: the engine would otherwise be
  listening with a secret nobody holds.
- **Trigger 3 — the CSPRNG CALL FAILED (F-3, added this remand):** `getrandom` **`0.2.17`**'s
  `pub fn getrandom(dest: &mut [u8]) -> Result<(), Error>` returns `Err`. The call is **fallible**, so the `Err` arm
  is a **real** fail-state of the generation step and not a formality; the boot must **refuse** exactly as triggers 1
  and 2 do — non-zero exit, **before** the bind, **one** stderr line on the fixed marker, and **no token material**
  (there is none). **Contract-level role:** proceeding on `Err` has only two available spellings and both are worse
  than refusing — an **all-zero/partially-filled buffer** is a *predictable* token (the one thing a transport secret
  may never be), and a **`panic`/`expect`** breaks §8.2's *"exactly ONE stderr line / no second line"* rule and its
  pinned exit code, because the panic hook writes its own output and the panic path chooses the status. The
  panic alternative is therefore a **named rejection with its cost** (§7.1), not an implementation choice.
  **Note the ordering invariant this creates:** trigger 3 is evaluated at the **generation** step and trigger 1 at the
  **construct/validate** step — i.e. both **before** the **wrap**, **before** trigger 2's write/flush and **before**
  the bind — so the steps and the three triggers are totally ordered by the **FIVE-MOVE** order `generate →
  construct/validate → wrap → hand-over → bind` (**AUTH-R4-1**, which restates the round-3-time four-move
  `generation → wrap → hand-over → bind` with the **validation** move made explicit), and a boot that
  fails any of them produces **no listener and no second line**.
  ***(AUTH REMAND ROUND 4, 2026-09-22 — AUTH-R4-1: the four-move spelling above is the round-3-time record
  (AUTH-R3-3), superseded because its premise — that a boot refuses **before** printing — was not drivable while
  trigger 1's home was the wrapper's unreachable `Err` arm. In force there is **ONE** spelling, the five-move order,
  printed at §4.4's bin-call-shape paragraph, §6.1 row 2, §8.3, `P-IM-44`, §15 and §16.2's one-home table; the
  three-move spelling `generation → hand-over → bind` that AUTH-R3-3 superseded is kept at §8.3 as **its own** dated
  record.***)***
  ***(AUTH REMAND ROUND 3, 2026-09-22 — AUTH-R3-3: this sentence read `generation → hand-over → bind` (three moves).
  Read as the **evaluation order** of the boot's steps it was the very reading §8.3 **refuses** (a hand-over write
  before the wrap would print a token for a boot that then refuses), while §8.3/§4.4/§6.1/`P-IM-44`/§15 all pin the
  four moves. The superseded three-move spelling is kept here as the dated record; in force there is **ONE** reading:
  `generation → wrap → hand-over → bind` (it is also the corrected spelling at §4.4's bin-call-shape paragraph; §8.3's
  own note already kept the three-move print as its dated record).***)***
  *(+ the AUTH-R4-1 marker directly above: the four-move spelling this note put in force is **itself** now the dated
  record, and the in-force spelling is the **five-move** one — `generate → construct/validate → wrap → hand-over →
  bind`. The record is kept in place rather than rewritten, so the loop's history stays readable.)*

  ***(D-43 ORDER AMENDMENT, 2026-12-14 — THE HAND-OVER PRECEDES THE WRAP.)*** The `generate → construct/validate →
  wrap → hand-over → bind` spelling above is the **pre-D-43 record**; the three trigger positions it orders are
  unchanged relative to one another (trigger 3 at generation, trigger 1 at the first construction, trigger 2 at the
  hand-over write), and all three still refuse **before the bind**. What moved is the **hand-over itself**: it is now
  evaluated **before** the provider probe/measurement and the store open, so the spawn-channel handshake cannot be
  blocked by provider work, and the layer's ONE installation site (`wrap`) follows the store work. The full order and
  the failure semantics are §8.3's D-43 marker; this note exists so §8.1's ordering sentence is not read as the
  in-force order.***
- **The per-request equivalent (pinned, because the record says the check is per request):** the
  **comparison** is evaluated per request and **never cached**; and if a process were ever to hold **no** token
  while the layer is installed, the layer must fail **closed** — every non-exempt request answers the
  unauthenticated outcome (§5.1). There is **no** "accept because we cannot compare" branch.

### 8.2 The exact refusal

| aspect | pinned |
| --- | --- |
| when | **before the bind**, at step **14b** (§3.3) — so **no listener is ever created**, and no port is left bound |
| exit | **non-zero** (`1`, the `open_store` precedent at `:1109`) |
| stderr | **exactly ONE line**, beginning with the fixed marker **`gnosis-server: `** (the bin's own precedent: `:1108`, `:1172`, `:1183`), naming the failure **class** — **one of the THREE trigger classes: a generation failure (trigger 3, §8.1), a declared-secret failure (trigger 1) or a hand-over failure (trigger 2)**; AUTH-R3-5 — the enumeration is **three**, matching §8.1's trigger set, not two — and **nothing else** |
| stdout | **nothing further** — no token, no partial token, **not even a prefix** of it — **for the three AUTH-stage refusal classes** (generation, construction/validation before the hand-over, and the hand-over write itself). ***(D-43 ORDER AMENDMENT, 2026-12-14: a refusal that occurs AFTER a successful hand-over — a store-open refusal, which now follows the token line by design — keeps the already-emitted token line; the boot still prints its one `gnosis-server: ` stderr line and exits non-zero before the bind, and the consumer discards the token. A provider that is unreachable or unusable is not a refusal: it settles `Degraded` and serves, as before. §8.3's D-43 marker carries the rationale.)*** |
| the stderr line's content boundary | **MAY** contain: the fixed marker, the failure class, the OS error's own display for a write/flush failure. **MUST NOT** contain: the token or any substring of it, the token's length, any candidate/presented value, the port, or store content |
| what must NOT happen | no bind, no partial serve, no retry loop, no fallback to auth-OFF, no "warn and continue", and **no** second stderr line |
| the precedent | `main`'s **`open_store` refusal** (`:1105-1111`: `eprintln!("gnosis-server: the durable store could not be opened: {e}")` + `exit(1)` **before** the bind) — `R-L6`'s *"the process tells the truth about which"* class |
| the observable for the red set | the three arms are unit-testable **at the lib seam** (trigger 1: assert the **fallible, lib-visible constructor** `try_from_declared_bytes` refuses an **empty or non-`32`-byte** slice with `Err(TransportAuthError::UnusableToken)` — **this `Err` IS trigger 1's home and the asserted arm (AUTH-R4-1)**; the **wrapper's** `Err` return is a **DEFENSIVE GUARD, retained and unreachable by construction** (§4.4/§8.1, AUTH-R3-2 + AUTH-R4-1), so **no case asserts it as a reachable arm** — the bin's `Err => exit(1)` arm is the same guard and is likewise asserted **only by source text** (`P-IM-44`'s limb (c) pins the call shape, not a live refusal); trigger 3: the generator's `Err` on `generate_declared_secret`; trigger 2: `write_secret_line` handed a failing writer) — see §13.1 `P-IM-48`'s observable. **A live spawn cannot exercise any of the three triggers on the landed bin**, and that is disclosed (§14 item 3) rather than asserted around |

### 8.3 Why the bin declares auth on EVERY boot (the default's scope, pinned)

`AUTH`'s **default is OFF in the LIBRARY** (§4.4) — that is what keeps `cargo test` hermetic. **The BIN is the
authenticating party the user ruled for**, so the bin declares auth on **every** boot: it always generates the token,
always writes the hand-over line, and always wraps its router. **Its `off` state is not a mode of the bin**;
consequently:

- **THE ORDER IN FORCE (D-43 ORDER AMENDMENT, 2026-12-14): the hand-over is emitted FIRST, before the provider work and
  the store open.** The transport-token handshake is **liveness-critical**: a consumer that cannot read the token
  cannot serve at all, and the measured failure was exactly that — with a configured and reachable provider the boot
  called `/api/tags`, the width embed and R-3's two-embed probe **before** writing the frame, so **no token arrived in
  25 s** while the engine worked; with a 2 s provider timeout the token arrived but the boot settled on the *provider*
  outcome, not the handshake. **In force the boot's order is:**
  **`generate → construct/validate → hand-over (write + flush) → provider probe / width measurement / R-3 usability
  probe → store open (refuse-or-open) → boot wiring + D-41 comparison → layer installation (wrap) → loopback bind`.**
  The router needs the store, so the layer's **single installation site** still wraps it once the store exists, and
  the wrap's token is re-derived from the SAME declared bytes after the hand-over — one generation site, one encoding
  site, one token source, one installation site; the constructor still occurs **twice in the bin's source text**
  (first before the hand-over, second after it and **before** the wrap). **Failure semantics, stated honestly:** a
  refusal *at* the auth stage (trigger 3 at generation, trigger 1 at the first construction, trigger 2 at the
  hand-over write) still emits **no token line** (§8.2's `stdout` cell); a refusal *after* the hand-over — a
  store-open refusal — still prints exactly **one** `gnosis-server: ` stderr line and exits **non-zero
  before the bind**, and the **already-emitted token line is the documented consequence** of putting the
  liveness-critical handshake first (the process never listens without a token the consumer holds; the consumer
  discards the token when the process exits). A provider that is unreachable or unusable is **not** a refusal: it
  settles `Degraded` and serves, as before. **The provider work is bounded where practical:** each provider call
  already carries the per-request timeout (the §9.5.6 knob, default `30 s`, band `1..=600 000 ms`), so the boot's
  provider work cannot hang indefinitely — but it **can** delay the engine's *status* (never the token): the handshake
  lands immediately and the status settles when the probe completes, `Ready`/`Degraded` as measured, or the boot exits
  with its one-line diagnostic. No mismatch is fabricated: D-41's comparison runs only on a **measured** provider
  width. **The instrument** is `P-IM-44`'s bin source-text sweep, re-pinned to the amended order: `generate` →
  `try_from_declared_bytes` (first) → `write_secret_line` → `try_from_declared_bytes` (second) → `wrap_with_transport_auth`
  → `TcpListener::bind`, with the bind last. The five-move bullet below is the **pre-D-43 record**, kept verbatim.
- ***(pre-D-43 record — SUPERSEDED by the amendment above, 2026-12-14)*** **The bin's step-14b ordering is pinned in FIVE moves, so the wrap's fallibility cannot reorder them
  (AUTH-R4-1, extending AUTH-R2-1):** `generate` → `construct/validate` → **`wrap`** → `hand-over` → `bind`, with the
  invariant **no token line is written before the wrap succeeds, and the refusal — the constructor's `Err` — precedes
  the hand-over and the bind.** **The hand-over's own value is RE-DERIVED from the same declared bytes, and that is the
  in-force shape (AUTH GREEN-STAGE FIX, 2026-09-22 — §4.4's block):** the wrapper consumes the move-2 binding
  (`AuthToken` is **not** `Clone`, §7.4), so move 4 calls `try_from_declared_bytes(&bytes)` again on **the same declared
  bytes** and hands **that** value to the helper — the declared bytes stay the single source, the generation site stays
  **one** (item (3), `src/auth.rs`) and the encode site stays **one** (the hand-over line); what the re-derivation adds
  is a **second construction**, and the bin's source text therefore carries `try_from_declared_bytes` **twice** — once
  **before** the wrap (move 2, the occurrence the ordering sweep positions between `generate_declared_secret` and
  `wrap_with_transport_auth`) and once **after** it (move 4, before `write_secret_line`). The constructor's validation
  (move 2) and the wrap (move 3) are both evaluated
  **before** the hand-over write (so an unusable declared secret — trigger 1, refused **at the constructor**, whose
  wrapper-side guard is unreachable by construction — or a generation failure — trigger 3 — refuses **without ever
  having written a token line**, which is what §8.1's ordering invariant and §8.2's *"stdout: nothing further"* cell
  jointly require), the hand-over still lands **before the bind** (§3.3), and **no arm writes a second
  stderr line** (§8.2). **The instrument of this order is `P-IM-44`'s limb (c):** the bin's own source-text sweep
  asserts the **textual order** of the generator call, the constructor/validate call, the wrap call, the hand-over
  call and `TcpListener::bind` (§13.1 `P-IM-44`, §15's ordering row, AUTH-R4-3) — and, per the green-stage shape above,
  the **`try_from_declared_bytes` needle is positioned by its first occurrence** (move 2's validation, before the
  wrap); the second occurrence (move 4's re-derivation) is required to sit **after** the wrap and **before**
  `write_secret_line`, so the sweep's needle **count** is **two occurrences, exactly one of them before the wrap**.
  *(A clause reading "the constructor appears exactly once in the bin" is superseded by this sentence — AUTH GREEN-STAGE
  FIX, 2026-09-22.)* *(The pre-remand table printed
  `generation → hand-over → bind` with the wrap implicit — the **three-move** dated record — and the round-3-time
  spelling `generation → wrap → hand-over → bind` — the **four-move** dated record, AUTH-R3-3 — is kept in place
  below; the in-force reading is the **five-move** one, and the earlier reading — wrap **after** the write — remains
  refused, because it would print a token for a boot that then refuses.)**
- the **16** spawn sites across **10** test files must read the token (§2.7, §6.2 row 12; in force **17** sites across **11** files — §2.7's dated marker) — the change-analysis's
  blast radius (correction 9), measured;
- `/engine/status` stays the readiness gate **because** it is exempt (§4.2 step 1), so the helpers' existing polling
  loops keep working **unchanged in their polling half**;
- **no configuration read is added** (§2.3), and the `0600` alternative's amendment is never owed.

**The rejected alternative, with its cost:** make the bin's auth **conditional on an existing configuration read**
(e.g. "auth on iff `GNOSIS_SERVER_STORE_PATH` is set") — **REJECTED** because it would couple transport security to an
unrelated durability knob, i.e. a durable-mode engine would be authenticated and an in-memory one would not, and a
consumer could not tell which without probing; the *"does this engine authenticate?"* question would become
answerable only by a **probe**, which is precisely the oracle §5.1 forbids.

---

## 9. The live battery — **`R-L10` is OWED** ***(DOC-REVIEW gate, gates 7+8 CONSOLIDATED, 2026-09-27 — IN FORCE `R-L10` IS **EXECUTED**: 53 PASS / 0 FAIL / 0 PARKED across three whole-set runs, plus §9.2 note 6's durable leg and the `R-L9` re-run (22/0/0); carrier `docs/specs/engine-transport-auth-live-report.md`. The heading's `OWED` is the spec-time record and is kept as that; the battery's `R-L10` row carries the status word.***)***, and §3.6's row count moves **`SIX ⇒ SEVEN`**

### 9.1 Why this unit owns a live row

`AUTH` changes the **spawn handshake** and the **router assembly** (the gate record's own framing; the change-analysis
adds that its hermeticity needs a new public lib item and that **nine** spawn helpers are in its blast radius — the
measured radius is **16 spawn sites in 10 files** (in force **17 in 11**, the blind set's driver added — §2.7's dated
marker), and the gate's `9` is kept as its dated record, §14 item
10). A lib-level green proves the layer **can** be applied; only a **spawned bin** proves that the boot **does** apply
it, that the hand-over line is observable **before** the port answers, and that the line is readable on a **piped**
stdout. Hence a live row, owed by this unit and by no other.

**§9.2 note 3 — the read rule criterion (i) implies, stated because the pre-remand wording was wrong (F-12).** The
pre-remand criterion read *"it is the **first** stdout line"*. That is **too strong a claim about the landed bin's
stdout** and it contradicts the design's own §7.3 reasoning, which pins a **labelled frame precisely because**
*"nothing forbids a future stdout line"* — i.e. the contract **anticipates** stdout output that is not the token.
In force the criterion is: **the first stdout line that MATCHES §7.3's frame** is the token line, and it is readable
**before the first successful `/engine/status` answer**. A reader must **scan** for the fixed prefix and take the
remainder; a reader that asserts *"line 1 is the token"* would fail on a correct engine the moment any other stdout
diagnostic lands, and would thereby **couple this unit's live row to an unrelated output decision**. What stays
strict: the frame's **exact bytes** (prefix, 64 lower-case hex characters, one `\n`), that the line appears **at most
once**, and the **ordering** claim (token readable first, port answering second). **The one thing a scanner must not
do** is skip *past* a non-matching line into a second line of the same frame kind — exactly one hand-over line exists
per boot (§3.3's cardinality rule), so the *first* match is the *only* match.

**§9.2 note 4 — criterion (i)'s ordering half has ONE instrument, and it is the live runner's driver.** The
*"readable before the first successful status answer"* claim cannot be discharged by any target in this repo's
`cargo test` suite (the lib-level rows spawn no child) or by this file's edit list; §13.1 claims **no** register row
for it (§9.2 note 1 stands). Its instrument is the **live-runner's own driver** — the out-of-tree harness that owns
the spawn (§14 item 9). A live pass that reads the token *after* the status poll and finds it still readable has
**not** established the criterion: the read must **precede** the first successful answer, or the criterion is
untested rather than passed.

***(AUTH GREEN-STAGE FIX, 2026-09-22 — GATE-5 BLIND-SET FIX, `RED-4`: **THE "NO `cargo test` TARGET CAN DISCHARGE IT" READING ABOVE IS OVER-STRONG AND IS SUPERSEDED.** The in-force reading, and the one the blind set discharges: **the LIB-LEVEL rows spawn no child** — §13.1's register is lib-level and claims **no** row for this criterion (note 1 stands) — **while the blind/live instruments DO spawn one, own BOTH of its pipes, and therefore CAN discharge both halves.** The blind set is a `cargo test` target that spawns the landed bin through `CARGO_BIN_EXE_gnosis-server`, and it reads the frame line **before** the first `/engine/status` poll, so criterion (i)'s ordering half is **observed from a test target**, not merely driver-owed; §9.2 note 4's *instrument* claim (the ordering claim is no lib-level row's, and a live pass that reads the token **after** the poll has not established it) is **unaffected and stays true**. **What remains driver-owed is the LIVE row, not the instrument class:** `R-L10`'s criteria still ride the out-of-tree live runner (§14 item 9, §9.3 note 2) — what this correction removes is the *universal* phrasing, which would have read as *"no `cargo test` target in this repo can"* and is **false of the blind set**. No figure, cap, term or criterion moves.***)***

***(DOC-REVIEW gate, gate 7+8 CONSOLIDATED, 2026-09-27 — THE DURABLE-MODE COVERAGE GAP OF NOTE 6 IS CLOSED BY OBSERVATION, and this marker is the in-force reading: the live runner's instrument **(1)** was executed (`engine-transport-auth-live-report.md` §3's durable leg — a spawn with `GNOSIS_SERVER_STORE_PATH` set to a **fresh temporary directory**, its hand-over frame read, then `POST /rag/query` token-less ⇒ **`401`** and with the token ⇒ the route's own **`503`**; `GET /engine/status` reports `"durability":"durable"`), and the blind set's `autg33` observed the same durable-backed pair independently. So *"an auth-on durable bin refuses a token-less request"* is **OBSERVED**, not assumed from the shared router; note 6's own closing sentence (*"neither is claimed here"*, the claim staying **assumed**) is **superseded in fact** and its text is kept above as the dated record. **Layer statement, so nothing is credited twice:** this is a **live/spawn** observation over the assembled binary — it is not a lib-level/node-suite result, and the node suite still covers the **lib** layer only.***)***

### 9.2 `R-L10`, the live row (the criteria, all spawn-observable over HTTP or over the child's pipes)

| criterion | the live action | pass criterion |
| --- | --- | --- |
| **(i) the hand-over line is observable BEFORE the port answers** | spawn the landed bin (`--port <ephemeral>`, **stdout piped**, `GNOSIS_SERVER_STORE_PATH` removed), read **one line** from stdout, and then poll `GET /engine/status` | the line matches §7.3's frame **exactly** (`gnosis-server: transport token: ` + `64` lower-case hex characters + `\n`); it is the **first frame-matching line**; and it is readable **before the first successful status answer** (the poll succeeds on the same or a later read, never earlier) |
| **(ii) `401` on every non-exempt class, token-less** | without the header, probe **one member of each** of the five classes of §2.5 (`POST /documents`… the CRUD family; one `POST /graph/…` row; `POST /rag/query`; **both** SSE paths `GET /rag/stream` and `GET /changes`; **both** paged reads `GET /wikis/:id/nodes` and `GET /wikis/:id/edges`) | every probe is **`401`**, `Content-Type: application/json` **exactly**, body key set/order `{code, message}` with `code == "unauthenticated"` — and, for the two SSE paths, **no** `text/event-stream` content type, **no** frame, **no** `cursor` frame, and no partial stream: the refusal is produced **before the stream opens** |
| **(iii) the same probes WITH the token reach the route** | repeat (ii) carrying `Authorization: Bearer <the line's token>` | each probe reaches its route's own outcome and is **never** `401`: CRUD ⇒ its own 200/4xx, override ⇒ its own 200/4xx, query ⇒ its own 200/4xx, both SSE paths ⇒ **200** with `text/event-stream` and their own first frames, both paged reads ⇒ their own 200/4xx. *(A route's own `4xx` counts as PASS — the criterion is "not `401`", i.e. that the layer admitted the request.)* |
| **(iv) the exempt route is reachable WITHOUT the token** | `GET /engine/status` with **no** header, from a cold child | **200**, `application/json`, and **none** of the forbidden contents of §4.5 (no id, no `seq`, no revision, no cursor, no path, no token substring) — the readiness gate a cold consumer needs |
| **(v) a WRONG token is the same `401` as a MISSING one (byte-identical)** | three probes on one non-exempt path: no header; `Bearer <64 hex chars, different from the token>`; `Authorization: Basic <same>` | all three ⇒ `401` with **byte-identical** status, `Content-Type` and body (`code` equal; `message` **not** asserted verbatim — §5.1) |
| **(vi) the token is NOT on stderr and NOT anywhere in the responses** | read the child's **stderr** (piped) to EOF after the run, and sweep every response body/header received in (ii)–(v) for the token **and for every prefix of it** | the token, and any prefix of it, appears **nowhere** in stderr and **nowhere** in any response — **the negative that makes §7.4 falsifiable live**. **AUTH-R3-9 — the stderr half's instrument is the LIVE DRIVER, not the landed helper:** the census of stdout configurations is **stdout-only** (§2.7: seven sites pin `.stdout(Stdio::null())`), while **`tests/blind_u4_cursor_paged_reads_greens.rs:79` also nulls the child's `stderr`** — so a `cargo test` target reusing *that* helper cannot observe the (vi) negative at all. **This criterion therefore rides `R-L10`'s own driver** (the out-of-tree runner that owns the spawn and pipes both streams, §9.2 note 4), and any helper that wants the (vi) negative must **un-null `stderr`** (pin `.stderr(Stdio::piped())`) as well as stdout |
| **(vii) a wrong method on a pinned row is `405` WITH the token, and `401` without it (the `A2`-order criterion)** | `GET` on each of the four `POST /graph/…` rows, once token-less and once with the token | **`401`** token-less, **`405`** with the token — i.e. auth precedes routing; this is `A2` §9.2 (viii)/(vii)'s conditioned pair, now observable with auth on (`a2-override-routes-spec.md` §9.2 (vii)) |
| **(viii) an unpinned path is `404` WITH the token and `401` without it** | `POST /graph/nope`, twice | **`401`** token-less, **`404`** with the token (the `A2` `P-IM-43` / `R-L9` (vii) control, conditioned) |

**§9.2 note 1 — the row claims no lib-level obligation, and no register cap, row, tag or id** (the `R-L4`/`R-L9`
precedent, `p2-gnosis-server-live-pending-battery.md` §3.6): the constant-time comparator, the encoding, the
fail-closed arms and the no-configuration-read witness are **lib-level** and are §13.1's rows. **Its park reason is
NONE in kind** — the bin's store is in-memory and the token needs no provider, no store path, no controlled stub and
no consumer amendment — so it holds only on this unit's own code (§12 item 6).

**§9.2 note 2 — criterion (ii)'s SSE half is the one a consumer must not misread.** The engine's part is *"refused
before the stream opens"*; the **consumer's** part — that its SSE reader must carry a custom header, which
`EventSource` cannot do — is **clause 3 of the appendix** (§10) and is **not** live-assertable from this repo (§14
item 6).

**§9.2 note 5 — criterion (vi)'s two streams are piped by the DRIVER, and the stdout census does not cover stderr
(AUTH-R3-9).** §2.7's `Stdio` census is a **stdout-only** instrument (it counts `.stdout(Stdio::null())` sites), so it
cannot report which helpers also drop **stderr** — and at least one landed helper does:
`tests/blind_u4_cursor_paged_reads_greens.rs:79` pins the child's `stderr` null in the same call that nulls its stdout.
The consequence, stated so no red set is built on a false instrument: **(a)** the *"the stderr-piped requirement"*
belongs to **`R-L10`'s driver**, which owns the spawn and pipes both streams, and the landed spawn helper that pins
`.stdout(Stdio::piped())` but leaves `stderr` dropped does **not** carry it; **(b)** any helper that wants the (vi)
negative must therefore **un-null `stderr`** (pin `.stderr(Stdio::piped())` beside the stdout pin) — reading only a
piped stdout can never exhibit it; and **(c)**
the lib-level half of (vi) is unaffected, because it sweeps in-process responses and a capture buffer, not a child's
descriptor (`P-IM-47`'s residence limb).

***(AUTH GREEN-STAGE FIX, 2026-09-22 — GATE-5 BLIND-SET FIX, `RED-4`: the same correction as note 4's marker, applied to the `stderr` half. The pre-fix phrasing — that criterion (vi)'s stderr half is *"not dischargeable by any `cargo test` target in this repo"* — is **SUPERSEDED** and kept as the dated record; in force, **the LIB-LEVEL rows spawn no child** (so a helper reused from *them* can never exhibit the negative), **while the blind set and the live driver both do** and both **own both pipes**: a `cargo test` target that spawns the bin with `.stdout(Stdio::piped())` **and** `.stderr(Stdio::piped())` discharges the stderr half, and the blind set discharges it. What stays in force, unchanged and load-bearing: **(a)** a **lib-level** row cannot carry the (vi) negative; **(b)** any helper that wants it must **un-null `stderr`** (the `blind_u4_*` helper's own `.stderr(Stdio::null())` defeats it); and **(c)** `R-L10`'s live pass still rides the out-of-tree driver — **the correction is to the universal phrasing, not to the live row's status**. No figure, cap, term or criterion moves.***)***

**§9.2 note 6 — the DURABLE-mode coverage gap: every token-presenting spawn runs an IN-MEMORY bin, so *"auth on in
durable mode"* is ASSUMED from the shared router rather than OBSERVED (AUTH GREEN-STAGE FIX, 2026-09-22 — finding
`A-15`).** The gap, recorded so no reader over-reads the landed coverage: **no spawned durable boot ever presents the
token.** The landed spawns split into two classes and **neither presents a token to a durable-mode child** —
**(a)** the **token-presenting** spawns are the helper-resident ones (§2.7's `11` helper-resident sites, §6.2 row 12),
and **every one of them env-removes `GNOSIS_SERVER_STORE_PATH`**, so the child they spawn is an **in-memory** bin
(criterion (i) above does the same explicitly); and **(b)** the **durable** spawns — the **five inline `blind_dd1_*`
spawns** (`tests/blind_dd1_durable_store_greens.rs:1729`/`:1763`/`:1785`/`:1831`/`:1891` at the spec pass; this
pass's reading of that file is `:1767`/`:1802`/`:1825`/`:1872`/`:1935`, §2.7 and §6.2 row 12) — **read the
hand-over line into an unused variable**: they satisfy §2.7/§6.2 row 12's *read* obligation, but the token is **never
presented** on any request, so no durable-mode child is ever admitted **or** refused **on the strength of a presented
token**. **Consequence, stated plainly:** the `401` matrix — §13.1 `P-IM-44`/`P-IM-45`'s lib-level rows and `R-L10`
(ii)–(viii) if the live pass is run — is exercised **only against an in-memory bin**, so *"an auth-on durable bin
refuses a token-less request"* is **assumed from the shared router** (the bin's step-14b wrap takes whichever
`router(store)` the store selection produced — §4.4, §6.1 row 2(b): **one** wrap site over **one** route set, whatever
the store) and **not observed**. **What would close it — two named instruments, one of them chosen per the remedy
taken:** **(1) a durable-backed bin in the live row** — spawn the bin with `GNOSIS_SERVER_STORE_PATH` set to a temporary
directory, read the hand-over line and run the token-less `401` / token-`not-401` pair against **that** child (a
durable-mode criterion, owed by the **live runner's driver**, not by any register row — the §9.2 note 4 boundary); or
**(2) a lib-level assertion on the shared router** — the cheaper half: assert that the store-selection path hands **one
and the same** wrapped router to `axum::serve`, i.e. that the durable and in-memory constructions both reach the **one**
`wrap_with_transport_auth` call (§13.1 `P-IM-44`'s bin source-text sweep already pins **one** wrap call over the whole
route set; the added leg would assert the durable branch reaches **that** call rather than an early serve). **(1)
observes the durable case end-to-end; (2) establishes the structure that makes the assumption sound.** **Does `R-L10`
cover it? NO — not as written:** criterion (i) spawns with `GNOSIS_SERVER_STORE_PATH` **removed** and no other criterion
re-spawns a durable bin, so `R-L10`'s `401` matrix is **in-memory-only**; closing the gap is therefore an **addition to
`R-L10`'s criteria (instrument 1)** or a **lib-level leg (instrument 2)**, and **neither is claimed here**. **No figure
moves by this note:** the spawn census stays **`16` sites / `10` files** (§2.7), `R-L10`'s criterion set is unchanged,
and no register row, cap or term is touched — the gap is a **coverage** record, and the durable-mode admission claim
stays **assumed** until one of the two instruments lands.

**§9.2 note 8 — criterion (iii)'s WELL-FORMEDNESS PRECONDITION **AND THE `/rag/stream` STRICT-HALF CARVE-OUT**, named so the criterion is satisfiable as written (AUTH GREEN-STAGE FIX, 2026-09-22 — GATE-5 BLIND-SET FIX, `RED-2`; `autg34`).** The blind set measured the strict half of (iii)'s SSE leg failing on the criterion's **own probe shape**: a **query-less** `GET /rag/stream` is answered **before any stream opens** by the route's **own** required-input refusal — `400` with a `validation_error` frame and *"query must be non-empty"* — so *"not `401`"* is exactly what it proves, and `200` + `text/event-stream` cannot be asserted of that request. The clause added, so the criterion is satisfiable **while every auth reading it makes stays exactly as pinned**:  ***(AUTH GREEN-STAGE FIX, 2026-09-27 — GATE-6/GATE-5 CONJOINT MEASUREMENT: the strict half is carved for `/rag/stream` and the READY precondition is named.** Two instruments (the live runner and the blind set) independently measured that `GET /rag/stream` **cannot** satisfy the strict half in the landed tree: **(a)** on the row's own provider-free spawn, the readiness gate answers **`503 engine_unavailable`** (the route's own outcome — the *auth* half, *never `401`*, is what the criterion proves there); and **(b)** even on a `Ready` engine the route's success path sends **no `Content-Type` header at all** (`src/bin/gnosis_server.rs`'s `rag_stream` success arm — the only `text/event-stream` site on a route is `changes_feed_handler`'s), so `200 + text/event-stream` is unreachable for this path in **every** environment state. *(DOC-REVIEW gate, gate 7+8 CONSOLIDATED, 2026-09-27 — the pre-existing transport defect this clause records is **FILED**: `docs/defects.md`'s `RAG-STREAM-SUCCESS-NO-CONTENT-TYPE` row (owner: the transport unit that owns the SSE surface), measured twice — by this unit's live runner and by its blind set. The `file:line` the row carries is `src/bin/gnosis_server.rs:484-490` — this pass's reading of `rag_stream`'s `Ok` arm, `(StatusCode::OK, body)` at `:489` with no `Content-Type` on the response.)* **In force, stated once:** criterion (iii)'s SSE leg is satisfied for **`/rag/stream`** by *any non-`401` outcome* (its own `400`/`503` included, with the well-formed probe still driven), and the **strict `200 + text/event-stream` half is asserted only for `/changes`** — whose handler does set the media type. The `/rag/stream` media-type gap is **not this unit's**: it is a pre-existing transport defect, filed in `docs/defects.md` for the transport unit that owns the SSE surface, and `AUTH` neither introduces nor fixes it.***)***

***(MEMBER-2 DISCHARGE — `SSE-RESPONSE-SURFACE`, 2026-09-27, the landing pass; `docs/specs/sse-response-surface.md` §6.1 member 2, this cell's range `engine-transport-auth-spec.md:1610` (note 8), plus its FILED pointer. The note-8 text above is KEPT VERBATIM as the dated record, per §6.1's never-delete rule.*** ***WHAT MOVES, in TWO places, and what does NOT:*** ***(i) clause (b) goes FALSE in its SECOND half.** *"even on a `Ready` engine the route's success path sends **no `Content-Type` header at all** … so `200 + text/event-stream` is unreachable for this path in **every** environment state"* — the first half was measured on the pre-fix tree and the arm has since been fixed, so it is no longer true; **the corrected clause (b):** *on a `Ready` engine the route's success arm now carries `Content-Type: text/event-stream` exactly (`src/bin/gnosis_server.rs:492-502`, the pinned builder chain's `.header(header::CONTENT_TYPE, "text/event-stream")` at `:498`), so the strict half is no longer unreachable by construction; this unit's own probe still does not reach it — for a different, still-live reason: the spawn is provider-free, so the pre-stream arm answers `503` (clause (a)).* ***(ii) the FILED pointer is DISCHARGED — the defect is FIXED, not filed.*** `docs/defects.md`'s `RAG-STREAM-SUCCESS-NO-CONTENT-TYPE` row (owner: the transport unit that owns the SSE surface) is now **FIXED** by the `SSE-RESPONSE-SURFACE` pass, together with its sibling `P-5` (the pre-stream `StoreError` arm, `src/bin/gnosis_server.rs:503-507`, now rendered through the `[[bin]]`-private helper `sse_frame_response`, `:114-124`); the row's `:484-490` `file:line` is re-pointed to `:492-502` there (§6.1 member 3). ***(iii) clause (a) STANDS unchanged*** — on the row's own provider-free spawn the readiness gate still answers `503 engine_unavailable`, so the carve-out is NOT deleted (§6.3 R-3: deleting it would delete a true clause). ***(iv) the auth half stands at FULL strength and is unmoved***

— no probe of any shape is `401`, and §9.2 (ii)'s token-less probe stays minimal and bare. ***Note 8's own sub-clauses — the well-formed-probe bullet and the "what this clause does NOT change" bullet below — are untouched by this unit.***

- **The well-formed probe, named:** for **each** SSE path the (iii) probe is issued with the **route's own required input present and valid** — for `GET /rag/stream`, a **non-empty `query`** (its one required query parameter; a bare route is the `validation_error` above, not an auth outcome), and for `GET /changes`, the path's own form (its parameters optional). **The strict half of (iii) applies to that well-formed request** — `200` with `Content-Type: text/event-stream` and the path's own first frames (`/rag/stream`'s own stream frames; `/changes`' `cursor` frame) — while a **malformed** request's own `4xx` is the *route answering*, which is the criterion's own *"not `401`"* shape and **not** a pass of the strict half.
- **What this clause does NOT change:** the **auth** half is **exactly as pinned** — every (iii) probe carries `Authorization: Bearer <the line's token>` and **no** probe of any shape is `401`; and §9.2 (ii)'s **token-less** probe stays **minimal and bare** (its claim is *"the layer refuses before the route reads anything"*, so a query-less request is the **stronger** probe there, and its `401` is asserted unchanged). **No figure moves:** `R-L10`'s criterion set, §2.5's class table, §13.1's rows, the caps and every census are untouched — this note names a **precondition** the criterion always implied and had not stated.

### 9.3 §3.6's row count moves **`SIX ⇒ SEVEN`** (a same-unit obligation, with both edits named)

***(DOC-REVIEW gate, gates 7+8 CONSOLIDATED, 2026-09-27 — BOTH EDITS HAVE LANDED and the `R-L9` RE-RUN MARKER HAS BEEN SUPERSEDED IN PART, stated once here so this section's obligations are not read as outstanding: **(a)** the battery's `R-L10` row is landed and its **status cell** now reads `EXECUTED LIVE — 53 PASS / 0 FAIL / 0 PARKED` (gate 6), with its superseded status text kept in place; **(b)** §3.6's ROW-COUNT RECONCILIATION reads **SEVEN** (`1 + 6 = 7` ✔, this pass's own count of the row starts); and **(c)** §9.3 note 2's `R-L9` re-run obligation is **DISCHARGED IN FACT** — the re-run was executed against the auth-aware bin at **22 PASS / 0 FAIL / 0 PARKED** (carrier `docs/specs/engine-transport-auth-live-report.md` §8.2), and the battery's `R-L9` row now carries the dated re-run marker (`docs/specs/p2-gnosis-server-live-pending-battery.md:222`, whose own marker names the carrier). **What remains owed is the row-level `Precondition` re-wording of §9.3 row 1 / `R-L10` and the `a2-override-routes-live-report.md` §2.4/§7.2 conditioning marker** (the state those cells described — *"the `AUTH` unit's layer does not exist"* — is measured false); both are reach/ownership limits reported by this pass, not silently dropped.***)***

| # | edit | cell | what it must say |
| --- | --- | --- | --- |
| 1 | the **`R-L10` row** | `p2-gnosis-server-live-pending-battery.md` §3.6's **main table**, after the `R-L9` row, carrying the four cells the section's rows already use (`Scenario` / `Live action` / `Precondition` / `Pass or fail criterion`) | the row of §9.2, with its park reason **NONE** (§9.2 note 1) and its status **CONTRACT-ONLY — NOT EXECUTED** until the live pass runs. ***(DOC-REVIEW gate, gates 7+8 CONSOLIDATED, 2026-09-27 — DONE, AND THE ROW'S STATUS WORD IS NOW `EXECUTED LIVE — 53 PASS / 0 FAIL / 0 PARKED` (gate 6, carrier `docs/specs/engine-transport-auth-live-report.md`), with the superseded `CONTRACT-ONLY — NOT EXECUTED` text kept in place as the battery row's own dated record. **What is still owed IN THE ROW is its `Precondition` cell's *"…which is OWED"* clause** — measured this pass: the status half of the row is landed and the precondition clause's *"the code is OWED"* reading is false in fact (`AUTH`'s code has landed: `src/auth.rs`'s six items, the bin's step-14b block, `Cargo.toml`'s `getrandom = "0.2"` line), so the row needs the same-unit precondition re-wording the `A2` precedent's §8 practice used. **Reported here as owed, not performed:** the row is a single physical line past this role's ~2000-character read window, so its `Precondition` cell cannot be spliced by this pass's instruments (the battery's own reach-disclosure clauses record the same class of limit). **Owner:** the role that owns the battery's long rows. The row's earlier `SIX ⇒ SEVEN` half is landed — §3.6 reads **SEVEN**.***)*** |
| 2 | the **count** | §3.6's heading/preamble and its **ROW-COUNT RECONCILIATION** paragraph (which in force reads *"§3.6 now carries **SIX** rows — five rows in the main table (`R-L5`/`R-L6`/`R-L7`/`R-L8`/`R-L9`) + `R-L4` in its own one-row table above it, SIX rows total"*) | **SEVEN** — the same structural form: `R-L4`'s one-row table (**1**) + the main table's **six** (`R-L5`/`R-L6`/`R-L7`/`R-L8`/`R-L9`/`R-L10`) = **7**. The superseded `SIX` (and the `FIVE` before it) are kept as the dated records, per the file's own discipline |

**§9.3 note 1 — the arithmetic, element-wise:** `R-L4` (**1**, its own one-row table) + `R-L5` + `R-L6` + `R-L7` +
`R-L8` + `R-L9` + `R-L10` (**6**, the main table) = **`1 + 6 = 7`** ✔. **No criterion of
`R-L4`/`R-L5`/`R-L6`/`R-L7`/`R-L8`/`R-L9` is touched**, and the six earlier rows keep their own park reasons
verbatim.

**§9.3 note 2 — the ordering caveat `A2`'s record states, from this unit's side (F-14: re-homed, because its
instrument is OUT OF TREE).** `a2-override-routes-spec.md` §9.2 note 1: *"`R-L9` … does not claim the AUTH unit's 401
behaviour (AUTH is independent; if it lands first, `R-L9`'s spawns must read the token — the gate record's ordering
caveat)"*. **A2 has already landed and `R-L9` has already been EXECUTED (`22 PASS / 0 FAIL / 0 PARKED`) against an
auth-free bin**, so if `AUTH` lands **after**, `R-L9`'s **spawn helper** must gain the token read (§6.2 row 12) while
**every one of its criteria stays valid** — because a spawn that **carries** the token is admitted, which is exactly
what (i)–(vii) assume.

**This is a re-run obligation on `R-L9`, not a criterion change — and it is a LIVE-RUNNER obligation, not an edit
this unit's list can discharge (F-14).** The distinction matters and the pre-remand text left it silent:

- **What this unit's edit list CAN discharge:** `R-L9`'s **spawn helper** gains the token read (§6.2 row 12, the
  same edit every other spawn site gets). That is a `tests/`-side edit and it is already priced.
- **What it CANNOT:** the **re-execution** of `R-L9`. `R-L9`'s live pass, its `22 PASS` count and its carrier
  artifact (`docs/specs/a2-override-routes-live-report.md`) belong to the **live-scenario runner** and its driver —
  the out-of-tree harness that owns the spawn, the ephemeral port and the HTTP probes. **No cell of §6 can execute
  it**, so the obligation is stated as: **the live runner must RE-RUN `R-L9` (and its sibling rows whose helpers
  spawn) after `AUTH` lands**, against the auth-aware bin, and record the new counts in the carrier. A `cargo test`
  green proves none of it.
- **The marker the re-run owes in the battery artifact:** `p2-gnosis-server-live-pending-battery.md`'s **status text
  for the executed rows** — `R-L9` (`A2`) and its siblings — gains a **dated re-run marker** reading, in substance,
  *"RE-RUN OWED after `AUTH` lands: the spawn helpers now read the hand-over line and present the token; every
  criterion is unchanged; the counts below are the pre-`AUTH` execution"*, **and the pre-`AUTH` counts stay printed
  as the dated record** (the battery file's own discipline). Without that marker, a reader of §3.6 sees a
  `22 PASS` row for a bin that no longer exists in that shape.
- **Where this sits in the ledger:** §14 item 9 carries the same obligation as a residual; §11 row 6's battery cell
  (the `R-L10` row + the `SIX ⇒ SEVEN` count) is the **landing** half and does **not** include the re-run — so the
  sweep is: **`R-L10`'s two edits (§9.3's table) + the re-run marker above**, and a landing pass that does only the
  first has left the second owed.

---

## 10. The consumer appendix — 6 clauses, clause-name-first, owed at `engine-wire-contract.md` §14.5

| # | clause | the contract |
| --- | --- | --- |
| **1** | **SECRET ACQUISITION** | The engine's **one** hand-over line arrives on the spawned process's **stdout**, **before** the port answers: `gnosis-server: transport token: <64 lower-case hex characters>`, one line, once per boot. **Read exactly that one line, take the remainder after the fixed prefix, and treat the token as OPAQUE** — do not trim, case-fold, decode or re-encode it. **Never log it, never echo it, never write it to a file, a crash report, a bug-report dump or a UI diagnostic.** A restarted engine has a **different** token: re-read the line on every spawn. |
| **2** | **THE BEARER HEADER** | Every request **except** `GET /engine/status` must carry `Authorization: Bearer <token>`. This includes `POST /rag/query` and **all** CRUD and override routes (the eleven document/wiki paths and the four `POST /graph/…` paths). **One** header value, one space after the scheme; the token is case-sensitive. `GET /engine/status` is the **only** route reachable without the token and is the correct readiness probe; it never returns engine content. |
| **3** | **THE SSE PATHS MUST STOP USING `EventSource`** | `GET /rag/stream` and `GET /changes` require the same header, and **`EventSource` cannot carry a custom header** — so both paths must be read with a **fetch-based reader** that sets the header explicitly, with **no auto-reconnect** (a reconnect that does not re-attach the header would answer `401`, and a browser's silent retry would turn an authentication failure into a stalled stream). On `401`, **re-acquire** the token if the engine was restarted, or **fail loud**. |
| **4** | **ERROR SURFACING — `401` IS A HANDSHAKE FAILURE, NEVER A SILENT DEGRADATION** | A `401` with `code == "unauthenticated"` means *the engine did not accept this transport's token*: the remedy is **re-handshake** (re-read the hand-over line from a fresh spawn) or **fail loud** to the operator. It must **never** be swallowed, retried silently, cached as an empty result, or mapped to a "no data" state. The body's `message` is **not** a contract token (it is not asserted verbatim and must not be parsed); `code` is. Note the engine's other transport code, `resync_required` (`400`, the paginated reads' cursor refusal), is a **different** class — do not conflate them. |
| **5** | **THE D2-FALLBACK DISTINCTION — THREE DIFFERENT FAILURES, THREE DIFFERENT REMEDIES** | **A transport authentication failure (`401 unauthenticated`) ≠ `EngineUnavailable` (the engine is down/unreachable) ≠ the shell's local `rag.*` fallback (a deliberate offline behaviour).** They are distinguishable and must be distinguished: `401` ⇒ the engine is **up** and **rejected this caller** (re-handshake or fail loud, clause 4); a connection failure ⇒ the engine is **not up** (start it, or take the documented local fallback); the local fallback ⇒ a *policy* choice the shell made, never an error path, and **never** triggered by a `401`. A fallback that fires on `401` would silently convert an authentication failure into fabricated answers. |
| **6** | **THE AUTHORITY ↔ CALLER MAPPING STAYS THE SHELL'S (C5)** | Which caller identity may edit what — and which `{source, authority}` pair the shell presents on a caller's behalf (`engine-wire-contract.md` §14.3/§14.4) — **remains the shell's policy**. The engine now **authenticates the transport** (this unit) and still **authorizes nothing**: it holds no user-facing credentials, compares no rank, and its `caller` field is still a decode-layer presence check that is dropped before dispatch. **The token proves possession of the spawn channel, not identity** — a shell that reads `401`-free responses as "this user is authorized" has inverted the boundary. |

**§10 note 1 — the appendix's home and count.** 6 clauses, matching the gate record's list (`:26`) clause for
clause: secret acquisition · the Bearer header · the `EventSource`→fetch switch · error surfacing · the D2-fallback
distinction · the authority↔caller mapping. Its home is `engine-wire-contract.md` **§14.5**, immediately after the
landed **§14.4** (the `A2` appendix, `:2055`) — the same table form, clause-name-first.

---

## 11. Tracker / record obligations — **the supervisor's**, named so the sweep is complete

| # | artifact | the edit |
| --- | --- | --- |
| 1 | `docs/decisions.md` | the **new ACTIVE row `GNOSIS-ENGINE-TRANSPORT-AUTH`** (the mechanism, the boundary, the `401`, the fail-closed rule, the accepted R-A exposure, the no-new-read fact) + a **dated in-place marker** on `GNOSIS-RBAC-EDIT-ENFORCEMENT` (`:126`) recording that the row is **amended as to the transport/residual half only** — the authorization-gate ruling is **unchanged and re-affirmed** — and that it is **never deleted** (F-15's sibling; N-5) |
| 2 | `docs/decisions.md` / `docs/HANDOFF.md` / `docs/defects.md` (the RBAC residue rows) | the **four-home** move of §6.3 cells 6–9, in **one** pass (one place leaves three records asserting the old boundary — `durable-store-spec.md` §5.4.A item 9's own rule) |
| 3 | `docs/HANDOFF.md` | (a) the **upstream reconcile ask** on the canonical contract (the `gnosis.md` authorization-gate clause — *cited, never edited here*); (b) the consumer-side half of the appendix (**ADOPT `engine-wire-contract.md` §14.5**, the additive clause of §6.3 cell 8 / **F-15**) and the **consumer obligations** it cannot be tested for here (§14 item 6) |
| 4 | `docs/next-steps.md` + `docs/pending.md` | the `AUTH` row's status transitions: spec authored (this file) → code authorized (the user's go-ahead) → red → green → live → **DONE**; and the `R-L10` park's lift |
| 5 | `docs/defects.md` | any finding this unit's gates return; **plus** the numeric residual §14 item 10 if the row count differs from the change-analysis's `9` |
| 6 | the battery | §9.3's two edits (the row + the `SIX ⇒ SEVEN` count), **plus** the **`R-L9` re-run marker** (`§9.3 note 2`, F-14) — the marker is an **edit**, the re-run itself is the **live runner's**, out of tree |
| 7 | `docs/specs/engine-wire-contract.md` `:227`/`:1979` | the two *"bind/auth/TLS + loopback enforcement (recorded shell-owned)"* cells: **auth** moves engine-side for the **transport** half, while **bind policy and TLS** remain the shell's — a **dated in-place annotation**, not a rewrite |

**No tracker is edited by this file.** Every row above is the supervisor's (or an owning unit's) landing.

---

## 12. What the TestWriter derives (red-set readiness)

1. **The red set is derived from THIS FILE ALONE.** Its shape:
   **3 new targets** (§6.2 rows 1–3) + the **7** count/corpus edit-targets (§6.2 rows 4–10) + the **16** spawn
   **sites** over **10** test files (§6.2 row 12; **11** helper-resident + **5** inline, the `a1` test-binary re-exec
   excluded — §2.7; **in force 17 sites over 11 files** — §2.7's dated marker, the blind set's own driver added)
   + the `gnosis_server_e2e` additions (§6.2 row 13), against the **`src/` = 6 cells** (5 edits + 1
   non-change pin, §6.2's pinned pointer / §15's `src/`-cell row). ***(AUTH REMAND ROUND 2, 2026-09-22 — AUTH-R2-4:
   this item printed the superseded **`12` spawn-helper sites** while §2.7, §6.2 row 12, §14 item 10 and §15 all read
   **16 sites / 10 files**; `12` now survives only inside the dated superseded block of §2.7. The item also names the
   `src/` count, which it previously omitted.***)***
2. **The compile-red half:** the lib module's items do not exist, so the new targets **cannot compile** — the
   `A1`/`A2`/`U4` precedent (*"compile-red from the new types/params is the honest red set"*), plus **one** array-type
   obligation (`blind_u2_query_post_greens.rs:174`'s `[&'static str; 5]`). ***(AUTH GREEN-STAGE FIX, 2026-09-22 —
   `A-16`: the superseded text read *"the three new targets"* **cannot compile**. In force **two** of the three exist
   at the green pass — `tests/gnosis_server_transport_auth_conformance.rs` and `tests/props_auth.rs` — because **the
   blind target `tests/blind_auth_transport_greens.rs` does not exist yet**: it is **gate 5's artifact** (§6.2 row 3),
   so the landed compile-red reading is the **two landed targets'** (header's green-stage bullet: **`8` compile errors
   / `0` assert-red**) and the blind target's own compile-red half is owed **when it lands**. **Nothing else is owed by
   this reconcile** — no other edit-target of §6.2 rows 1–13 is missing.***)***
3. **The assertion-red half:** §13.1's **7** rows, all `[RED — code OWED]` ***(DOC-REVIEW gate, gates 7+8 CONSOLIDATED, 2026-09-27 — the `[RED — code OWED]` label is the spec-time record of the red stage and is kept as that; **in force the seven rows are EXECUTED and report `HELD`**, with the executed vector `49, 35, 8, 12, 44, 26, 13 = 187 ≤ caps 350 ≤ 400` and every row reporting a verdict (`tests/props_auth.rs`, 8/8 including the 9th budget witness; the gate-5 report's §2 quotes the run). The label's own content — *"the lib seam does not exist"* — is false in fact of the landed tree, so no reader should take it as current.)***, plus the **9th** budget witness; the
   **7** count/corpus assertions of §6.2 (rows 4–10, re-derived by F-5: `4 + 1 + 2`); and the **22** transport-code
   disjointness pairs of the new code (`1 code × 22 §11 codes = 22`), inside the **132**-pair sweep
   (`6 × 22` — the §5.5 **family**, executed as **one case with 132 sub-checks**, §13.1 note 2). The **tree-wide**
   form is `7 × 22 = 154`, priced in §13.1 `P-TP-10`.

   ***(AUTH GREEN-STAGE FIX, 2026-09-22 — GATE-5 BLIND-SET FIX, `RED-3`: **THE ON-PATH TARGET'S PATH SPELLING IS
   CORRECTED.** The blind set's `autg35` measured that the path this item, §6.2 row 1 and §15's *new test targets* row
   pinned — `tests/gnosis_server_transport_auth_conformance.rs` — **resolves to no file**: the landed tree carries that
   target as **`tests/auth_transport_conformance.rs`**, which is the name **`Cargo.toml`'s own `AUTH` block** carries
   (`Cargo.toml:207`/`:221`). **The superseded spelling is kept verbatim above and in §6.2 row 1's own dated record as
   this pass's dated record; in force the target's path is `tests/auth_transport_conformance.rs`** — §6.2 row 1 and
   §15's cell carry the corrected cells, and the remaining prints of the old spelling in this item, in §12 item 6, in
   §16.5's `A-16` row and in the header's green-stage bullet are read as the corrected name. **This is a naming
   correction and NOT a missing file:** the target **exists**, it is one of the **two** landed new targets, and every
   figure the item states is unmoved — `3` new targets, `7` count/corpus edit-targets, `16` spawn sites over `10` files,
   the `src/` = `6` cells, **`53 + 2 = 55`** at the green pass and **`55 + 1 = 56`** when the blind target lands — so
   the `53 ⇒ 56` arithmetic reproduces exactly as pinned and **no count moves by this correction**.***)***

   ***(AUTH REMAND ROUND 1, 2026-09-22 — F-8: the pre-remand text
   read "the **5** count/corpus assertions of §6.2" and "the **24** transport-code disjointness pairs". Both were
   wrong from this file's own terms: §6.2's count/corpus class has **7** edit-targets (its own derivation, `6 + 1`
   pre-remand, `4 + 1 + 2` in force), not `5`; and this unit's own new pairs are **`1 × 22 = 22`**, not 24 — the `24`
   matches no term in the file (the §11 map is 22 rows, and no 24-row set exists anywhere in this unit's terms).
   Both corrected figures now reproduce: **`7`** from §6.2's row list and **`22`** from `1 × 22`.***)***
4. **The blind set's claims (independently authored):** the hand-over frame's shape and its **pre-bind observability**;
   the `401`-vs-`200` matrix over the five classes of §2.5 **including both SSE paths and both paged reads**; the
   exempt route's `200` + no-content predicate; the **byte-identity** of the failing responses; the **absence** of
   the token (and of every prefix) from every response and from stderr; the comparator's structure; the fail-closed
   arms at the lib seam; and the sixth code's disjointness.
5. **What the red set must NOT include:**
   - any new `StoreError` variant, §11 row, `wire_code()`, `code_table()` row, golden or **`DecodeError` variant**;
   - any change to `route_bijection()`/`ENGINE_ENDPOINTS`/the route count (the layer is not a row);
   - any assertion of the `message`'s **wording** (§5.1) or of a **per-failure-class** message (forbidden by §5.2);
   - **any timing test** of the comparison (§4.3) — the instrument is the source-text probe; and **no
     failure-injection seam is added by this unit** (AUTH-R3-4(b)): the generation-`Err` limb is carried by a
     **source-text assertion** over the generator (the repo's own source-text-witness precedent, §4.3's `P-TP-6`
     `RT(1)`–`RT(3)` / `P-IM-18` / `P-SM-11` class), so the **seam census stands at the 6 items of §13.1 `P-IM-48`**
     and no seventh, test-only path into the token type exists (§7.5 refuses that class of seam for entropy);
   - any assertion that `P-TP-6`'s witness or the config-read counts (**`1`** + **`4`**) move;
   - any assertion that a **token** reaches a log, a file, a status surface or a response;
   - any assertion about the **consumer's** SSE reader (§14 item 6);
   - any expectation that the spawned **bin's** fail-closed arm is exercisable (§8.2's observable is the lib seam).
6. **Trio expectation.** The baseline is the landed suite's last recorded run (`A2`'s landing: **`1060 passed /
   0 failed / 1 ignored` on `53` targets**, both environment states). This unit adds **3** targets
   (**`53 ⇒ 56`**) and the pass count rises by the new targets' test counts — **not pinned here** (a TestWriter
   pins the exact figures at the red stage). The `1 ignored` is unchanged, both environment states are required, and
   `fmt --check` / `clippy --all-targets` / `build` stay clean. ***(AUTH GREEN-STAGE FIX, 2026-09-22 — `A-16`: the
   superseded wording above is kept verbatim; in force the suite runs on **`55`** targets at the green pass, not on
   `56` — the landed `53` + the **two** new targets that exist there (`tests/gnosis_server_transport_auth_conformance.rs`
   and `tests/props_auth.rs`) = **`53 + 2 = 55`** ✔, because **the `tests/blind_auth_transport_greens.rs` blind target
   does not exist yet** (it is **gate 5's artifact**, §6.2 row 3) — **and the `56` is reached WHEN that blind target
   lands** (`55 + 1 = 56` ✔). **Nothing else is owed by this reconcile:** no third target is missing and no existing
   target's count is short. The green-stage reading is **`1077 passed / 0 failed / 1 ignored` on `55` targets**
   (header's green-stage bullet), recorded here as **the pass's reading, not a contract claim** — the item's own
   *"not pinned here"* clause still governs the TestWriter's red-stage pinning.***)***
7. **The blind-file convention binds the count edits** (§6.2 rows 5/9 are **blind** files): they move only in the
   same pass as the census, and a red set must not "fix" a blind file unilaterally — the `A2` §4.5 item 3 rule.
8. **The new code's one-line home is pinned for the red set:** a red set that finds `"unauthenticated"` produced in
   **two** places (e.g. both the lib layer and a second bin renderer) has found a **contract violation**, not a
   convenience — §13.1 `P-TP-10`'s observable asserts the exact-count. **In force the ONE home is the lib
   (`src/auth.rs`), beside the layer (AUTH-R3-1): the code's literal is rendered there and nowhere else, and the bin
   has no renderer for it (the pre-remand bin-renderer reading is kept as a dated record at §5.3/§6.1/§6.2/§14 item 2).**

---

## 13. The typed register (7 rows) + the execution plan + the budget witness

***(DOC-REVIEW gate, gates 7+8 CONSOLIDATED, 2026-09-27 — READ THIS BEFORE ANY ROW BELOW: the register's `[RED — code OWED]` labels and its red-stage readings are the **spec-time record**; **in force the seven rows are EXECUTED and all report `HELD`**, at the unmoved caps `[50, 40, 45, 75, 45, 40, 55]` (`Σ caps = 350`) and the unmoved id block `P-IM-44`…`P-IM-48`/`P-SM-12`/`P-TP-10`, with the executed vector `49, 35, 8, 12, 44, 26, 13` (`Σ = 187 ≤ 350 ≤ 400`), every case `≤` its own cap, and the 9th budget witness landed (§13.5). Instrument: the executed `tests/props_auth.rs` target — **8/8**, its printed per-row counts equal to the seven terms above and all seven `HELD=true` (quoted in the gate-5 report's §2, `docs/specs/engine-transport-auth-greens.md`). No id, kind, cap, `strat:` id or tag moved by the landing.***)***

**Home:** this file (**`docs/specs/engine-transport-auth-spec.md` §13**), **not** an existing register file — the
`A1`/`A2`/`U4`/`durable-store-spec.md` precedent (a unit register beside the unit contract). **The ids this file
claims are the reserved space** named in the supervisor's brief: **`P-IM-44`…`P-IM-48`, `P-SM-12`, `P-TP-10`** —
**seven ids = seven rows, the ceiling of this unit's reservation** — and **none of them re-claims** an existing id.
**Measured this pass (a docs-wide sweep for the three families):** the highest ids in use are **`P-IM-43`** (`A2`, `a2-override-routes-spec.md` §13.1),
**`P-SM-11`** (`A2`, ibid.) and **`P-TP-9`** (`A2`, ibid.); no file contains `P-IM-44`…`P-IM-49`, `P-SM-12`/`P-SM-13`
or `P-TP-10`/`P-TP-11`, so **every id this file claims is free**, and the sibling **`P2`**-file families
(`p2-gnosis-server.md`'s `P-IM-16`…`P-IM-19`/`P-SM-8`/`P-TP-6`; `durable-store-spec.md`'s `P-IM-20`…`P-IM-25`/
`P-SM-9`/`P-TP-7`) are untouched. **No `F-` row, no §6/FS-n row, no ninth kind.**

### 13.1 The register

| id | kind | invariant | observable (an executable assertion, or a named instrument for a source-text probe) | `strat:` | tag | cap |
| --- | --- | --- | --- | --- | --- | --- |
| **`P-IM-44`** | IM | **The layer covers EVERY non-exempt row, per request, at ONE outermost site — and no route can be added outside it.** ∀ of the **20** non-exempt `(verb, path)` rows of §2.5's partition: a token-less request ⇒ **`401`**, and the same request with the valid token ⇒ **not `401`**; **plus the `6` near-miss spelling cases of the exempt path's boundary corpus** (the six seeded draws of the form family that DENOTES `/engine/status` without BEING it — §4.2 (d)'s path-comparison rule exercised from the coverage side; **AUTH GREEN-STAGE RECONCILE, 2026-09-22**), so this row's terms read **`42 + 1 + 1 + 1 + 6 = 51` ≤ cap `51`** (§13.1 note 2's table, §13.2; ***(the pre-`U5-INDEX-AVAILABILITY` reading was `40 + 1 + 1 + 1 + 6 = 49` ≤ cap `50` — SUPERSEDED 2026-09-27 by the CAP AMENDMENT, which moves this row's `20 × 2` matrix to `21 × 2 = 42` cases with the unit's new `POST /engine/maintenance` row and moves the cap `50 ⇒ 51` with it; the superseded pair is this row's dated record, and the AUTH-R2-6 pricing rule — both factors printed, the matrix priced as CASES — is unchanged.***)***); and the enforcement site is **exactly one** — the wrapper is applied **outside** the router's whole route set, so `route_bijection()` carries **no** auth row (still **21**), the live `router()` still declares **18** `.route(` calls for those **21** rows ***(`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — **THE PAIR ABOVE IS SUPERSEDED IN FACT; the superseded spelling is kept verbatim as this row's dated record, and no rule, cap or case of `P-IM-44` moves.*** In force `route_bijection()` carries **22** rows (`src/server.rs:86-126`) with **19** `.route(` calls in the live `router()` (`src/bin/gnosis_server.rs:1042-1081`): the unit's operator-only `POST /engine/maintenance` row is the 22nd and its registration the 19th (`docs/specs/u5-index-availability.md` §8.2/§8.3; this row's own matrix scope is stated in the `20 ⇒ 21` cap-amendment marker above, which is unmoved). The `21`/`18` pair is the `AUTH`-landing-time reading and is **not** to be cited as the current census; the clause-name-first rule applies (the clause is *the table is unmoved by the auth layer* — still true, since `AUTH` adds no route — and the numbers are conveniences that this unit's own route moves).***), and **no** per-route guard exists anywhere. **The five classes are each covered, including BOTH SSE paths and BOTH paged reads.** **The five-move boot order is this row's FOURTH limb (AUTH-R4-3):** the row's bin source-text sweep also asserts the **TEXTUAL ORDER** of `generate_declared_secret` → `try_from_declared_bytes` → `wrap_with_transport_auth` → `write_secret_line` → `TcpListener::bind` (§8.3's order, with the bind last and **no** token-line write before the wrap) — the repo's own source-text precedent, and the one instrument the five-move order has. ***(D-43 ORDER AMENDMENT, 2026-12-14 — THE ORDER THIS ROW ASSERTS IS RE-PINNED:** the hand-over is emitted **first**, before the provider probe/measurement and the store open, so the in-force textual order is `generate_declared_secret` → `try_from_declared_bytes` (**first**) → `write_secret_line` → `try_from_declared_bytes` (**second**) → `wrap_with_transport_auth` → `TcpListener::bind`, bind last. The `generate → … → wrap → … → hand-over` spelling just above, and the position sentences that follow, are the **pre-D-43 record**. The constructor still occurs **twice**: the first before the hand-over (consumed by it), the second after the hand-over and **before** the wrap. §8.3's D-43 marker is the authority; the live witnesses are `tests/d43_handshake_order.rs`.)*** **The `try_from_declared_bytes` needle is positioned by its FIRST occurrence (AUTH GREEN-STAGE FIX, 2026-09-22):** the bin's step-14b block calls the constructor **twice** — move 2's validation, **before** the wrap, which is the occurrence this order checks, and move 4's re-derivation of the hand-over's own value, **after** the wrap and **before** `write_secret_line` (§4.4's block; §6.1 row 2; §8.3) — so the sweep asserts **two occurrences, exactly one of them BEFORE the wrap**, and the other four needles keep their printed positions unmoved. *(A clause reading "the constructor appears exactly once in the bin" is **superseded** by this sentence; the in-force reading is **exactly once before the wrap**.)* **The seam this row's matrix wraps is the SIX items of §13.1 `P-IM-48`, in the canonical numbering of §0's SEAM-ITEM NUMBERS pin (AUTH-R4-2/R4-4):** the generator is item **(3)** `generate_declared_secret` and the hand-over helper is item **(4)** `write_secret_line`, both **lib-visible** (the bin calls the generator; `P-IM-47` calls the helper), and where this row's tail still carries the round-2-time ordinal spellings, **read the names** — the numbering is that pin's and nowhere else's. ***(AUTH REMAND ROUND 2, 2026-09-22 — AUTH-R2-1: the bin's call site is FALLIBLE, and its limb (c) below pins the call SHAPE — the wrapper call is the **only** call, and its `Ok` result is what `axum::serve` receives (`match gnosis::wrap_with_transport_auth(router(store), token) { Ok(app) => app, Err(_e) => <refusal> }`, or the `?`-equivalent, §4.4/§6.1 row 2). The superseded bare-`Router` call the round-1 text printed has no error channel and cannot host §8.1's trigger 1.***)*** ***(AUTH REMAND ROUND 1, 2026-09-22 — F-4: the 20-row matrix quantifies over the TEST-OWNED router (test-visible `route_bijection()` + stub handlers, §4.4), because the bin's handlers are `[[bin]]`-private and a lib item cannot assemble the bin's route set; and F-9: the **exempt leg is DROPPED from this row** — it is `P-SM-12`'s cell alone (see note 1). F-1: the `.route(` count is **18**.***)*** **[RED — code OWED]** | `auth_layer_covers_every_row` — (a) the on-path probe over the test-owned router (§4.4): `20` rows × `{no token ⇒ 401, token ⇒ ≠401}` (**and NOT the exempt row's `200` — that is `P-SM-12`'s assertion, F-9**); (b) `route_bijection().len() == 21` with no auth-looking row; **(d) the FIVE-MOVE ORDER limb (AUTH-R4-3, carried inside limb (c)'s sweep over the bin's own text):** the textual order `generate_declared_secret` → `try_from_declared_bytes` → `wrap_with_transport_auth` → `write_secret_line` → `TcpListener::bind`, with the bind last and the token-line write after the wrap — **needle-position** assertions over the same source text, **1 case**; (c) **the source-text sweep over the BIN** — F-4's instrument — must find : exactly **one** `wrap_with_transport_auth` call in the bin, **FALLIBLE** (the `match`/`?` shape of §4.4/§6.1 row 2: one call, whose `Ok` result is the expression `axum::serve` receives), and **no second call site** anywhere in `src/`;_auth` **call site** in `src/bin/gnosis_server.rs` (one call in the bin's text: the `Ok` arm's binding is not a second call), **whose single call is the expression whose `Ok` result the one `axum::serve` receives** — i.e. the call's receiver is a `match` scrutinee (or a `?`-terminated `let`) and **no** other binding of the serve's `app` exists, so the layer is **outermost** and **not** applied inside `fn router`; **no** per-route auth registration (`fn router`'s `.route(` list is byte-wise free of any wrapper/guard/layer name); and the `.route(` call count in `fn router`'s own region is **18** (`18 + 0` added by this unit). | `strat:auth-layer-coverage` | `AUTHIM44` | **51** |
| **`P-IM-45`** | IM | **The unauthenticated outcome is ONE pinned response, byte-identical across every failing presentation — no oracle.** ∀ of the **ELEVEN** presentation failures of §4.6 (missing header; empty value; whitespace-only; scheme-only; non-`Bearer` scheme; two spaces; trailing whitespace; wrong length; upper-case character; well-formed-but-wrong token; **and the repeated-header form — §4.6's *"exactly one `Authorization` value is required; multiple values ⇒ the unauthenticated outcome"*, which the round-4 pass found stated in §4.6 and missing from this corpus until AUTH-R4-7**): the response is **`401`**, `Content-Type` **exactly `application/json`**, body key set/order `{code, message}` with `code == "unauthenticated"`, **no** `WWW-Authenticate`, **no** envelope — and **∀ two of the ELEVEN, the three bytes (status, content-type, body) are EQUAL**. The `message` is **one fixed literal** carrying **no** presented value, **no** token substring, **no** length, **no** path/method, **no** failure reason. **No store effect occurs** (`epoch()`/`journal_len()` unmoved; the store is never entered). **[RED — code OWED — and the corpus is WIDENED (AUTH GREEN-STAGE RECONCILE, 2026-09-22): this row's terms read `35`, the twelve generated wrong-token draws added to the eleven probes.]** | `auth_failure_is_byte_identical` — the **12 generated wrong-token draws** (the owed negative generator: twelve seeded draws whose lengths **straddle** the token's `64`, so the wrong-length, the wrong-charset and the well-formed-but-wrong forms all lie inside the drawn domain; each draw is its own case, with the message sweeps walked inside it); the **11** probes (the **executed cases** — the eleven presentation failures, one per form); the **10** forbidden-content sweeps over each message (the presented header value, each token prefix, the path, the method), run **inside** the probe's case; the **`C(11,2) = 55`** byte-equality comparison legs run **inside** the probe's case (the unordered pairs' status/content-type/body equalities — every pair among the ELEVEN equal on the three bytes, i.e. all `11 × 10 ÷ 2 = 55` pairs); the `epoch()`/`journal_len()` unmoved assertions per probe; the `WWW-Authenticate` absence and the exact media-type check (the `F15` form). **`12 + 11 + 10 + 2 = 35` terms against a cap of `40`, with the 12 drawn wrong-token cases priced per drawn instance and the 55 pair comparisons as sub-checks (§13.1 note 2's counting convention; **AUTH GREEN-STAGE RECONCILE, 2026-09-22** — the draws are the owed negative generator `tests/props_auth.rs` lands in the same window).** | `strat:auth-no-oracle` | `AUTHIM45` | **40** |
| **`P-IM-46`** | IM | **The comparison is STRUCTURALLY constant-time over the full token: no early exit, no prefix acceptance, no branch on the match count — and a wrong-length presentation is still refused.** ∀ presented values, the comparator examines **all** token bytes: **no** `break`/mid-body `return`/`?`-bail after the bytes are being examined (**limb 1**); **no** prefix-based success (`starts_with`, a length-gated `==`, a `[..n]` slice comparison) and **no** success path that does not require every byte (**limb 2**); **no** counting/indexing/conditioning on **how many** bytes matched (**limb 3**). The **wrong-length** case is **handled**: a shorter or longer presented token is **refused** (§4.6's tenth form), by the same single final comparison — **not** by a pre-loop length check that returns early. The comparator's own text is the **only** spelling of the comparison — no second `==`-over-the-token site exists in `src/`. ***(AUTH REMAND ROUND 1, 2026-09-22 — F-16: the pre-remand invariant banned *"any `return` in the body"* and *"a length `if`"*; both are **over-strong** and are dropped. A trailing `return acc == 0` and a comparison that *handles* length without skipping the loop are **permitted**; what is forbidden is the early exit, the prefix acceptance and the match-count branch, and the wrong-length handling requirement is **kept**.***)*** **[RED — code OWED]** | `auth_constant_time_structure` — **a SOURCE-TEXT PROBE** (the named instrument; §4.3 states why a timing test is rejected) over the one comparator fn, with the needles derived from the **three prohibitions** of §4.3: (a) **limb 1 — no early exit:** the loop body contains **no** `break`, no `return` and no `?`-propagated bail (a `return` as the **whole body's final** expression is **not** a needle hit — the probe matches `return` only at a position the loop can reach mid-iteration); (b) **limb 2 — no prefix acceptance:** no `starts_with`, no `[..`, no length-gated `==`, and the only comparison of the accumulated value is **one** final one; (c) **limb 3 — no match-count branch:** no counter incremented on equality, no indexing by a match position, no conditional whose predicate reads the accumulator; (d) **the wrong-length handling:** ≥1 case per direction (shorter, longer) asserting the **refusal**, and the probe asserts the refusal is not reached by a pre-loop early return; (e) a `src/`-wide sweep finds **no** other comparison of the secret (no `token ==`, no `candidate ==`, no `starts_with` on either) — and the probe's needles are **built at runtime** (the `A2` `P-TP-9` needle rule), so the probe does not match its own text. | `strat:auth-constant-time` | `AUTHIM46` | **45** |
| **`P-IM-47`** | IM | **The secret's lifecycle is exact: 32 CSPRNG bytes ⇒ 64 lower-case hex characters, handed over as ONE framed line on stdout, once per boot, before the bind — and resident only in memory.** ***(AUTH GREEN-STAGE FIX, 2026-09-22 — `A-17`: this row's **terms**, re-priced to §13.1 note 2's convention and stated AT THIS ROW'S HEAD because the row's own terms clause sits past this pass's per-line read cap — see the gap below: the row's terms are its **generated instances**, `1` charset case (the token's `64` character positions are **sub-checks inside that one case**) + `1` round-trip + `2` generation draws + `1` frame-bytes case + `1` failing-writer arm + `1` generation-`Err` arm + `3` residence sweeps + `1` hand-over-helper signature/error-channel check ⇒ **`1 + 1 + 2 + 1 + 1 + 1 + 3 + 1 = 11` ≤ cap `75`**, and the layer's executed Σ re-derives to **`164`** (§13.2). **In force this row's terms read `11`, and any clause in this row's own observable cell that prices the charset as `64` cases — or this row's total as `74`, the `64 + 1 + 2 + 1 + 1 + 1 + 3 = 73` + `1` chain — is SUPERSEDED by this sentence** (the file's own remedy for an unreadable tail, §16.1's READ-REACH DISCLOSURE / §16.5's gap 1).***)*** ***(AUTH GREEN-STAGE RECONCILE, 2026-09-22 — the sibling target's runtime count: this row's terms are `12`, and its tenth limb is the frame-injectivity corpus the `A-17` clause above did not yet carry, because `P-IM-47`'s widened frame corpus landed in the same window as that re-pricing. In force:*** **`1` charset case (the `64` character positions walked as sub-checks inside it) + `1` round-trip + `2` generation draws + `1` frame-bytes case + `1` failing-writer arm + `1` generation-`Err` arm + `3` residence sweeps + `1` hand-over-helper signature/error-channel check + `1` **frame-injectivity corpus** (the owed generator: a `∀`-over-a-pair-set of **distinct** frame inputs, its **`C(8,2) = 28`** pair legs walked as **sub-checks inside that one case**) ⇒ `1 + 1 + 2 + 1 + 1 + 1 + 3 + 1 + 1 = 12` ≤ cap `75``1 + 1 + 2 + 1 + 1 + 1 + 3 + 1 + 1 = 12` ≤ cap `75``1 + 1 + 2 + 1 + 1 + 1 + 3 + 1 + 1 = 12` ≤ cap `75`, and the layer's executed Σ re-derives element-wise to **`187`** (§13.2). **The `11` this row read under `A-17` is the dated record of that pass; the `12` here is in force, and any clause in this row's own observable cell that prices the row as `11` — or the charset as `64` cases, or the row as `74` — is SUPERSEDED by this sentence.*****)*** **This row's two named instruments are lib-visible entries of the seam (AUTH-R4-2), and its terms CALL them:** the generator is item (3) `pub fn generate_declared_secret() -> Result<[u8; 32], TransportAuthError>` (the two-generation draw and the generation-`Err` arm both go through it) and the hand-over helper is item (4) `pub fn write_secret_line<W: std::io::Write>(writer: &mut W, token: &AuthToken) -> Result<(), std::io::Error>` (the capture-buffer round trip and the failing-writer arm both call it) — the canonical numbering is §0's SEAM-ITEM NUMBERS pin. ∀ generated token: length **64**, character set `[0-9a-f]`, and the encoding is a bijection from **32** bytes (**`32 × 2 = 64`** — the round-trip is asserted); **∀ two generations, the values differ — discharged PROBABILISTICALLY (§7.5), not by a generation seam:** the assertion detects a constant/dead generator and its own pass probability is `1 − 2⁻²⁵⁶` per pair, which §7.5 states so the red set claims no more; the hand-over frame is **`gnosis-server: transport token: ` + token + `\n`, on stdout, exactly once**, and the helper **fails** rather than proceeding when its writer fails; the **generation is FALLIBLE** (`getrandom 0.2.17`'s `Result`, §7.1) with its `Err` arm asserted to **refuse** (the third fail-closed trigger, §8.1) and **never** to yield a buffer; and **no** token (nor any prefix of it) appears in any response body/header, in stderr, in a status surface, in a journal or in any file written by the unit — and the token type exposes **no** `Debug`/`Display`/`serde`/byte-slice surface. ***(AUTH REMAND ROUND 1, 2026-09-22 — F-17: the two-generations obligation's instrument is chosen and stated (§7.5's probabilistic reading); F-3: the `Err` arm joins this row's corpus because the call is fallible.***)*** **[RED — code OWED]** | `auth_secret_lifecycle` — the round-trip and charset corpus over generated tokens; the two-generation inequality (**a probabilistic draw, §7.5**); the hand-over helper's exact emitted bytes on a capture buffer and its `Err` on a failing writer; **the generation `Err` arm** — instrument **PINNED (AUTH-R3-4(b)): a SOURCE-TEXT ASSERTION** over the generator's own text in `src/auth.rs` (that `getrandom`'s `Result` is matched/handled and never `unwrap`ped/`expect`ed/`unwrap_or_default`ed — the repo's own source-text-witness precedent, §4.3), **not** an injected-failure path: **no failure-injection seam is added anywhere in this unit**, so the seam census stays exactly the **6** items of §13.1 `P-IM-48`; the stderr/response/file sweeps for the token and every prefix (the §9.2 (vi) criterion's lib half); the compile-level absences asserted by a source-text sweep on the type's derives. | `strat:auth-secret-lifecycle` | `AUTHIM47` | **75** |
| **`P-IM-48`** | IM | **The hermeticity seam exists and is total: an auth-OFF default, ONE auth-ON WRAPPER taking an already-built router and an explicitly supplied secret, and NO new configuration read.** **The seam's items are SIX, pinned by name, by exact Rust spelling AND by visibility (F-4; counted by AUTH-R2-3 + AUTH-R3-2 + AUTH-R4-2, whose narrowing closes the *"module-private or `pub`"* licence this row carried until round 4; the canonical numbers are §0's SEAM-ITEM NUMBERS pin, AUTH-R4-4):** (1) `pub struct AuthToken` (opaque; no `Debug`/`Display`/`Clone`/`serde`/byte-slice surface); (2) the **fallible, lib-visible constructor** `pub fn try_from_declared_bytes(bytes: &[u8]) -> Result<AuthToken, TransportAuthError>` (AUTH-R3-2, re-exported with the rest): `32` bytes ⇒ `Ok(token)`, empty / not-`32` ⇒ `Err(UnusableToken)` — one variant per refusal class, never a panic and never a partially-built token, **and this `Err` is trigger 1's drivable home (AUTH-R4-1)**; (3) the **GENERATOR** — `pub fn generate_declared_secret() -> Result<[u8; 32], TransportAuthError>`, **lib-visible and callable** (the bin calls it, §6.1 row 2(b); a test draws **two** tokens through it, §7.5; `P-IM-47`'s terms name both), the **only** source of *generated* tokens (`getrandom 0.2.17`'s fallible call, §7.1), whose `Err` is `CspRngUnavailable` (trigger 3) — **the module-private spelling is the REJECTED reading, and its cost is those three cells (§4.4's visibility rule)**; (4) the **HAND-OVER HELPER** — `pub fn write_secret_line<W: std::io::Write>(writer: &mut W, token: &AuthToken) -> Result<(), std::io::Error>`, **lib-visible**, writing §7.3's frame to the caller-supplied writer, with the writer type and the error channel **named** (the writer's own `std::io::Error`, which is trigger 2's arm — never a `TransportAuthError` variant); (5) **one comparator** — module-private **BY DESIGN** (§4.3), asserted by `P-IM-46`'s structural probe over its own text and **exempt from the visibility limb**, with *"it is the only spelling of the comparison in `src/`"* the assertion that replaces a call; (6) the **single wrapper entry point**, **FALLIBLE** — `pub fn wrap_with_transport_auth(app: axum::Router, token: AuthToken) -> Result<axum::Router, TransportAuthError>` — re-exported at the crate root under the F11 precedent, **with the lib-visible error type `pub enum TransportAuthError { UnusableToken, CspRngUnavailable }` that its signature names** (AUTH-R2-1/R4-2: the error type is the **signature half of items (2), (3) and (6)** — one variant per refusal class — not a further item; §6.1 row 1 prints the same six); **and the wrapper's own `Err` return is the DEFENSIVE GUARD — retained, unreachable by construction on every landed path, and never asserted as a reachable arm (AUTH-R4-1)**; the **generator calls item (2) internally** (so a generated token always satisfies it) and a **`cargo test` target calls it directly** to build trigger 1's input, which is what makes this row's unusable-token arm derivable rather than assumed. The lib's default path requires **no** token and behaves as the landed router does (∀ of the 20 non-exempt rows, a token-less request is admitted ⇒ **not `401`**); the wrapper, on a **usable** token, enforces §5.1 on all 20 rows and on no others; a **declared-but-unusable** token (empty / not `32` bytes) makes the wrapper **RETURN `TransportAuthError::UnusableToken` — it never returns a wrapped router, never panics and never degrades to an unwrapped passthrough** — which is the §8.1 trigger-1 arm, homed here; and **nothing in the unit reads or sets the process environment** (no `std::env::var`, no `args()`, no `env!`-for-secrets). ***(AUTH REMAND ROUND 2, 2026-09-22 — AUTH-R2-1: the error channel is added, because the round-1 seam's bare-`Router` return could not express the refusal three cells already required (this row's invariant, its observable's `1` unusable-token arm, §14 item 3); the infallible-non-empty-`AuthToken`-constructor alternative is REJECTED with its cost at §4.4. AUTH-R2-3: the items are counted at **5** — the round-1 row enumerated 4 while §15 counted 5.***)*** ***(AUTH REMAND ROUND 1, 2026-09-22 — F-4: the pre-remand row said "ONE auth-ON constructor" and implied the lib could assemble the bin's route set; both are superseded — the seam takes a router, and the OFF/ON matrices run over the TEST-OWNED router of §4.4.***)*** **[RED — code OWED]** | `auth_hermeticity_seam` — the **compile-level signature assertion** by name and Rust spelling (`wrap_with_transport_auth(app: axum::Router, token: AuthToken) -> Result<axum::Router, TransportAuthError>`, callable from a `cargo test` target — i.e. `axum` is reachable as a **normal** dependency for lib and test targets alike, and `TransportAuthError` is **nameable** from a test target, which is what lets the `Err` arm be asserted rather than inferred); the OFF-default matrix (20 rows admitted token-less — a property of the **TEST-OWNED** router only, whose hermeticity reading is `P-TP-6`'s unchanged witness, §4.4/AUTH-R2-5); the ON matrix over the **test-owned** router (20 rows `401` token-less / ≠`401` with the token); the unusable-token refusal at the wrapper; a source-text probe over the new module asserting **0** environment reads, paired with `P-TP-6`'s **unchanged** counts (`1` `args()` + `4` `var(`) — the witness left unamended by construction. | `strat:auth-hermetic-seam` | `AUTHIM48` | **46** |
| **`P-SM-12`** | SM | **The exempt route is reachable without the token AND carries no store content.** ∀ request to `/engine/status` with **no** header: **`200`**, `application/json`, and the body's top-level key set is **exactly** `{schemaVersion, idFormat, state, version, subsystems, lastError, durability}` with `subsystems` exactly `{store, graph, lexical, vector, embedding, reranker}` — and **no** value in the body is derived from store content: **no** document/wiki/node/edge id, **no** fact key, **no** community id, **no** journal/`seq` value, **no** revision, **no** cursor, **no** file path, **no** token byte or prefix — and **the body carries no content-derived variable-length data** (§4.5, F-18: it varies with the state variant, the six booleans and `lastError`, and with nothing else). **The exemption is a PATH comparison** (§4.2 (d), N-2): `/engine/status` **with any query string** is exempt; **`/engine/status/`, `/Engine/Status`, `/engine/statuses`, `//engine/status` and any dot-segment spelling are NOT exempt** (they fail the layer ⇒ `401` token-less). **This row is the exempt route's ONLY cell** (F-9: the *"no token required"* leg is **not** `P-IM-44`'s, see note 1). **[RED — code OWED]** | `auth_exempt_status_has_no_content` — the token-less status probe over the **test-owned** router whose `/engine/status` is the **real** `health()` render (§4.4) with the exact key-set assertions (top level **7** keys, `subsystems` **6** bools), the value-domain assertions per key (the four `EngineState` names, the three `durability` literals, the one fixed `lastError` literal or `null`, `version == CARGO_PKG_VERSION`), and the **forbidden-content sweeps** (the id/`seq`/cursor/path/token-prefix needles) after seeding a corpus through the **lib API** — so "no content" is asserted **against a non-empty store**, not an empty one; plus **the path-variant probes** (query-string ⇒ exempt; the five near-miss spellings of §4.2 (d) ⇒ `401`). | `strat:auth-exempt-no-content` | `AUTHSM12` | **40** |
| **`P-TP-10`** | TP | **The transport spelling exists EXACTLY ONCE, at the pinned spelling and status, is disjoint from the §11 map, and the closed sets did NOT move.** **The code `"unauthenticated"` is produced by exactly one site** — the **lib-visible renderer in `src/auth.rs`** (AUTH-R3-1: the layer is the lib's wrapper, so the renderer is the lib's, and the bin has **no** renderer for this code); the one-site count is a source-text count over `src/` for that literal, and it must be exactly **1**, with **no** second (bin-side) literal; it renders **`401`** with `Content-Type: application/json` exactly; ∀ of the **22** §11 codes, `StoreError::from_wire("unauthenticated", Some(m)) == None` (and `code_table()` contains **no** such row — still **22** rows, all 22 `code_table()` codes pairwise distinct); **`StoreError::from_wire` still resolves a known §11 code** (the positive control — the round-4 pass found this limb in the row's own enumeration and counted it as a term, so its terms read **12** and this clause is the seventh of them, AUTH-R4-5; **and this pass's corpora-widening reconcile adds its eighth priced limb — the `1` one-site instrument self-test — so its terms read `13` in force (§13.1 note 2's table, §13.2, §16.6: `12 ⇒ 13`)**; the **six** §5.5-family codes and the **seven** tree-wide transport spellings are each disjoint from the §11 map; **no** `DecodeError` variant was added (`request_decode_code`/`request_decode_status` are defined on exactly the same **5** inputs, `None` outside); and **no** new `StoreError` variant exists (still **22**). ***(AUTH REMAND ROUND 1, 2026-09-22 — F-6: the sweep is `7 × 22 = 154` pairs over the tree's spellings (the family's `6 × 22 = 132` is its sub-sweep), and both are executed as **ONE case per sweep** with the per-pair comparisons as sub-checks — §13.1 note 2's counting convention. F-10: "produced by exactly one site" means one **spelling site**, per §5.3's spelled-out criterion.***)*** **[RED — code OWED]** | `auth_transport_code_disjoint` — the one-site source-text count (the spelling's exactly-once home); the `401` + media-type + key-set/order assertions; **the tree-wide `7 × 22 = 154` disjointness sweep as ONE case** (with its family sub-sweep `6 × 22 = 132` and the new code's own **`1 × 22 = 22`** pairs named inside it); `code_table().len() == 22` with the new code **absent**; the §5.5 five-input totality/symmetry assertions **unchanged**; the `StoreError`-variant count **22**; and the negative that **no** §11 status is `401`. **Terms: `1 + 1 + 2 + 5 + 1 + 1 + 1 = 12` cases, of which the two sweep cases cover `132` and `154` sub-checks respectively** (the §13.1-note-2 table prices them the same way). | `strat:auth-code-disjoint` | `AUTHPTP10` | **55** |

**§13.1 note 1 — no row asserts another row's invariant.** `P-IM-44` is the **coverage + single-site** claim;
`P-IM-45` the **response-bytes + no-oracle** claim; `P-IM-46` the **comparator's structure**; `P-IM-47` the
**secret's lifecycle + hand-over frame**; `P-IM-48` the **seam + hermeticity**; `P-SM-12` the **exempt route's own
state and content-freedom**; `P-TP-10` the **code's spelling/status/disjointness + the unmoved closed sets**.
**Where two rows touch one surface they assert different things, and the one shared cell is NAMED as shared (F-9):**
`P-IM-44` asserts *"each of the **20 non-exempt** rows is behind the layer"* — **it asserts nothing about the exempt
route** — and `P-SM-12` asserts *"the one exempt row requires no token, shows no content, and is reached by the path
comparison"*. **The exempt row is `P-SM-12`'s cell, alone:** the pre-remand overlap (a *"no token required"* leg in
**both** rows) is **dropped from `P-IM-44`**, so this note is true as written and neither row re-asserts the other's
claim. `P-IM-47` asserts the hand-over **frame and residence**; `P-IM-48` asserts that the **seam** exists and that
the default is OFF. **A row that needed another row's invariant would be removed, not re-worded** (the `A2` §13.1
note 1 discipline).

**§13.1 note 2 — the cap's own reason, per row, with each cap's terms printed and the cap ≥ its terms.** The caps are
**priced by the row's obligation count, and every cap is at or above its own terms** (a cap is a MAXIMUM, so the
relation is `terms ≤ cap ≤ 100`; the executed corpus is pinned at the red stage, §13.4 item 2).

**The executed-count convention, stated ONCE so every row's terms and its cap agree on the same unit (F-6/F-7; extended
and applied to every row by `A-17`).**
One **executed case** is **one generated instance the row counts**, and a **sweep** — a matrix, an ordered-pair
comparison, a `∀`-over-a-pair-set — is **ONE case**, with its **per-element comparisons executed as sub-checks
inside that case**. A row's **terms** therefore price **cases** (sweeps, rows, probes, limbs), **never** the pairs or
sub-checks a sweep walks, and a row that wants `N` pairs counted individually must print `N` **cases** and carry a
cap of at least `N`. **The unit is the SAME for every row (A-17):** a row whose obligation the contract *enumerates* —
`64` character positions, `132`/`154` pairs, `11` presentation forms — does **not** thereby gain `64`/`132`/`154`/`11`
cases; it gains the **generated instances it counts**, with the enumerated item walked **inside** the case. **The seven
rows of the table below are all readable against this ONE convention** — it is stated nowhere else, and no row prices a
sub-check family as cases.

***(AUTH GREEN-STAGE FIX, 2026-09-22 — GATE-5 BLIND-SET FIX, `RED-5`: **`P-TP-10`'s ONE-SITE NEEDLE IS DESCRIBED IN THE UNIT THE LANDED SPELLING SATISFIES — the INVARIANT is unchanged.** The invariant is, in force as before: **the code `"unauthenticated"` is produced by exactly one site, the lib-visible renderer in `src/auth.rs`**, with **no** second (bin-side) spelling. **What is superseded is the needle's description:** the row's invariant cell reads *"the one-site count is a source-text count over `src/` for **that literal**"*, and that phrasing reads **`0`** over `src/` as landed — the landed renderer **composes** its JSON body (the body is one `const` of the code's **escaped** byte sequence inside a Rust string literal), so there is **no standalone plain-quoted `"unauthenticated"` literal** to count (measured: the plain-quote spelling occurs in `src/` **only inside a doc comment**, which is why counting it measured a comment and left a real second renderer invisible — the exact defect the landed instrument was corrected for). **The in-force needle, in the unit the landing satisfies:** the count is over the code's **ESCAPED byte sequence as a Rust string literal** — `\"unauthenticated\"` — taken over `src/` **after comments are stripped**, and it must be **exactly `1`**, in **exactly one file** (`src/auth.rs`, the lib's renderer), with the **bin's** comment-stripped text carrying it **`0`** times. **That is the one-site instrument's own landed shape and its sibling target's own message** (`tests/props_auth.rs`'s escaped-needle + comment-strip instrument, whose positive control is the `1` one-site instrument self-test the row's terms already price). **Nothing else moves:** the count's **value** is still **exactly 1**, the invariant (*one producing site*), the code's spelling, its `401` status, its media type, the `22`-code disjointness sweeps, the closed sets, the row's terms (`13`) and its cap (`55`) are all **unmoved and re-affirmed**.***)*** **Consequence, applied in this remand:** `P-TP-10`'s two sweeps are **1 case each**
(`132` and `154` **sub-checks**, not cases — F-6), `P-IM-45`'s `C(11,2) = 55` pair comparisons are **sub-checks inside
its 11 probes** (F-7; the count moved `10 ⇒ 11` probes with AUTH-R4-7's eleventh presentation form, so the pair family
is `C(11,2) = 55`, not `10 × 2 = 20` — AUTH-R5-7), **`P-IM-47`'s `64` charset checks are sub-checks inside its ONE
charset case** — one generated token whose `64` character positions are examined (AUTH GREEN-STAGE FIX, 2026-09-22,
`A-17`) — and `P-IM-44`'s `20 × 2` matrix is **`40` cases** because its terms print **both** factors — **and its terms carry one further priced limb: the `6` near-miss spelling cases of the exempt path's boundary corpus** (six seeded draws of the eight-form family of spellings that DENOTE `/engine/status` without BEING it, §4.2 (d)/§13.1 `P-IM-44`; **AUTH GREEN-STAGE RECONCILE, 2026-09-22 — the corpus the sibling target `tests/props_auth.rs` lands as its owed negative generator**), `40 + 1 + 1 + 1 + 6 = 49` — while **its `20`-row matrix and its near-miss draws keep every per-element comparison inside the case**.
**No cap moves: the caps stay `[50, 40, 45, 75, 45, 40, 55]` and `Σ caps = 350`** (§13.2). ***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — the sentence above is SUPERSEDED, kept verbatim as this clause's dated record. **The user's ruling: the two caps move and the coverage stays.** The route `POST /engine/maintenance` adds a row to the register's non-exempt partition, so `P-IM-44`'s and `P-IM-48`'s matrices — which walk **every** non-exempt row — each gain **two** cases (`NON_EXEMPT_ROWS` `20 ⇒ 21`, i.e. `20 × 2 = 40 ⇒ 21 × 2 = 42` cases per row), their executed terms move `49 ⇒ 51` and `44 ⇒ 46`, and the two caps those terms are measured against move with them: **in force the caps are `[51, 40, 45, 75, 46, 40, 55]` and `Σ caps = 352`** (`51 + 40 + 45 + 75 + 46 + 40 + 55 = 352`, re-derived element-wise at §13.2). Five of the seven terms and five of the seven caps are unmoved; `352 ≤ 400`, max `75 ≤ 100`, and every executed term `≤` its own cap. `AUTH`'s cap sum stays **outside** the `1592` binary ledger (§13.5 item 3, re-derived below: its terms are D-D1's `400` plus the p2 side's `400 + 127 + 355 + 310`, and this layer is none of them). Every figure in this file that carries the cap vector or `Σ caps` is amended in place with this same dated marker, each superseded `350` reading kept as its record.***)***

**The one row that prices a matrix as CASES, and why — stated once, so the row has ONE reading (AUTH-R2-6).**
`P-IM-44` is the **single** row whose terms print **both factors** of its matrix, so its `21 × 2` is priced as
**`42` cases** and its terms total **`51` ≤ cap `51`**; its siblings price the same *kind* of 2-limb structure as
**sub-checks** (`P-IM-45` = `11 + 10 + 2 = 23` with its `C(11,2) = 55` pair comparisons inside the 11 probes — the
pair legs are a **sub-check family over the ELEVEN**, AUTH-R5-7); `P-TP-10` = **one
case per sweep**, its `132`/`154` pair walks as sub-checks; and **`P-IM-47` = `12` cases, its `64` charset checks
inside its one charset case (AUTH GREEN-STAGE FIX, 2026-09-22 — `A-17`; the tenth limb is the frame-injectivity corpus,
AUTH GREEN-STAGE RECONCILE, 2026-09-22)**). **Both readings are legitimate under the convention above
— the convention fixes *what one case is*, and a row may price a matrix either way as long as its terms, its
observable and its cap agree in ONE unit — and `P-IM-44` does so in cases: `42` cases + `1` route-table check + `1`
source-text sweep + `1` five-move textual-order check + **`6` near-miss spelling cases (the owed negative generator, AUTH GREEN-STAGE RECONCILE, 2026-09-22)** = `42 + 1 + 1 + 1 + 6 = 51`, cap `51`.** **The alternative — re-pricing `P-IM-44` to `21` cases with the two states as
sub-checks — is NOT taken here, because it would change a row's terms while its cap stays `51`, i.e. it would be a
re-pricing with no behavioural effect; the sibling rows' `20`-per-state form is what the convention *permits*, not what
it *requires*.** *(This note is the row's one reading; the cap `51` covers either pricing, so no cap moves.)* ***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27: this clause's pre-amendment figures `20 × 2` / `40` cases /
`49 ≤ cap 50` / `cap 50` are kept as the dated record in the row's own cells above; the pricing RULE is unchanged,
and only the matrix's row count (`20 ⇒ 21` on the non-exempt partition) and the cap it is measured against
(`50 ⇒ 51`) moved.***)***

| row | its own terms (printed) | terms | cap |
| --- | --- | --- | --- |
| `P-IM-44` | `21` rows × `2` states (**`42`** cases, the matrix priced as its two printed factors — **the ONE row priced this way, per this note's AUTH-R2-6 clause; the cap covers either pricing**) + `1` route-table check + `1` bin source-text sweep + **`1` five-move textual-order check (AUTH-R4-3)** + **`6` near-miss spelling cases (the exempt path's boundary corpus — the owed negative generator; AUTH GREEN-STAGE RECONCILE, 2026-09-22)** | **51** | **51** |
| `P-IM-45` | the `11` probes (cases — the eleven presentation failures, AUTH-R4-7) + **`12` generated wrong-token draws (their own cases: twelve seeded draws whose lengths straddle the token's `64`; AUTH GREEN-STAGE RECONCILE, 2026-09-22)** + `10` forbidden-content sweeps + `2` absence/media-type checks — **with the `C(11,2) = 55` pair comparisons as sub-checks inside the probes** | **35** | **40** |
| `P-IM-46` | `5` probe limbs + `1` `src/`-wide sweep + `2` runtime-built needles | **8** | **45** |
| `P-IM-47` | **`1` charset case** — the `64` charset checks are **sub-checks INSIDE that one case** (one generated token, its `64` character positions examined; AUTH GREEN-STAGE FIX, 2026-09-22, `A-17`), **plus** `1` round-trip + `2` generation draws + `1` frame-bytes case + **`1` frame-injectivity corpus — the `∀`-over-a-pair-set of distinct frame inputs whose `C(8,2) = 28` pair legs are sub-checks inside that one case (AUTH GREEN-STAGE RECONCILE, 2026-09-22)** + `1` failing-writer arm + `1` generation-`Err` arm + `3` residence sweeps + **`1` hand-over-helper signature/error-channel check (AUTH-R4-2)** = `1 + 1 + 2 + 1 + 1 + 1 + 3 + 1 + 1 = 12`. ***(superseded text, kept verbatim: *"`1` charset case — the `64` charset checks are **sub-checks INSIDE that one case** (one generated token, its `64` character positions examined; AUTH GREEN-STAGE FIX, 2026-09-22, `A-17`), **plus** `1` round-trip + `2` generation draws + `1` frame-bytes case + `1` failing-writer arm + `1` generation-`Err` arm + `3` residence sweeps + **`1` hand-over-helper signature/error-channel check (AUTH-R4-2)**"*, terms **`11`** — that pricing predated the row's widened frame corpus, and the `12` above is in force)*** ***(further superseded text, kept verbatim: *"`64` charset cases + `1` round-trip + `2` generation draws + `1` frame-bytes case + `1` failing-writer arm + `1` generation-`Err` arm + `3` residence sweeps + **`1` hand-over-helper signature/error-channel check (AUTH-R4-2)**"*, terms **`74`** — that pricing counted the `64` character positions as cases, which the convention above forbids)*** | **12** | **75** |
| `P-IM-48` | `21` OFF-default rows + `21` ON rows + `1` unusable-token arm (the **constructor's** `Err(TransportAuthError::UnusableToken)` return — trigger 1's home, AUTH-R4-1; **AUTH-R3-2/R4-1: its input is built by the seam's fallible constructor `try_from_declared_bytes`, whose own `Err` is what the arm asserts — so the arm is derivable from this file alone, and the wrapper's `Err` is the DEFENSIVE GUARD, not asserted as reachable**) + **`1` generated length corpus (the owed generator: a `∀`-over-a-length-set on ONE subject — every presented length in `0..=64` except the valid `32` — whose `64` per-length checks are sub-checks inside that one case; AUTH GREEN-STAGE RECONCILE, 2026-09-22)** + `1` env-read sweep + `1` signature assertion = `21 + 21 + 1 + 1 + 1 + 1 = 46`. ***(superseded text, kept verbatim as that window's record: the same five limbs without the length corpus, terms **`43`**; and, at the `20`-row window, `20 + 20 + 1 + 1 + 1 + 1 = 44` with cap **`45`** — that vector is SUPERSEDED by the `U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27, which moved this row `20 ⇒ 21` OFF/ON rows, terms `44 ⇒ 46` and cap `45 ⇒ 46`.)*** | **46** | **46** |
| `P-SM-12` | `1` key-set assertion + `6` subsystem keys + `5` value-domain sets + `6` forbidden-content needles + **`1` token-byte/prefix needle (the row's own seventh needle — A-5, AUTH GREEN-STAGE RECONCILE, 2026-09-22)** + `1` query-string-exempt probe + `5` near-miss path probes + **`1` seeded content corpus (one subject seeded through the lib API, so "no content" is asserted against a NON-EMPTY store — AUTH GREEN-STAGE RECONCILE, 2026-09-22)** = `1 + 6 + 5 + 6 + 1 + 1 + 5 + 1 = 26` | **26** | **40** |
| `P-TP-10` | `1` one-site count + `1` status/media-type pair + `2` sweeps (**ONE case each**: the tree-wide `7 × 22 = 154` and its family sub-sweep `6 × 22 = 132`, whose pairs are sub-checks) + `5` decode-domain symmetry + `1` `code_table()` count + `1` variant count + **`1` known-code resolution (the `StoreError::from_wire` positive control, AUTH-R4-5)** + **`1` one-site instrument self-test (the owed positive control on the one-site count itself — AUTH GREEN-STAGE RECONCILE, 2026-09-22)** | **13** | **55** |

**Every term in that table is ≤ its row's cap, and the caps did not move** — the *terms* moved to agree with the
**unit** the convention fixes (cases, not sub-checks). **The seven terms in force read `51, 35, 8, 12, 46, 26, 13`
(`Σ = 191 ≤ Σ caps = 352 ≤ 400`) — the values the layer's own `#[test]`s accumulate, re-derived element-wise at
§13.2.*****(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — **this sentence's `49, .., 44` / `187` / `350`
reading is the pre-amendment record and the two matrix rows' caps move with their terms**: `P-IM-44` `49 ⇒ 51` with
cap `50 ⇒ 51`, `P-IM-48` `44 ⇒ 46` with cap `45 ⇒ 46`, because the register's non-exempt partition gained the unit's
`POST /engine/maintenance` row (`NON_EXEMPT_ROWS` `20 ⇒ 21`) and those two rows' matrices walk **every** non-exempt
row. `P-IM-45`/`P-IM-46`/`P-IM-47`/`P-SM-12`/`P-TP-10` and their caps are unmoved. The two moved rows above are the
table's ONE home for their new terms and caps; the `20`-row readings are kept inside each row's superseded span.***)***
***(AUTH GREEN-STAGE RECONCILE, 2026-09-22: this table and the row cells above are reconciled to the
**runtime counts the sibling targets report** after the corpora were widened (the owed negative generators). Five of the
six moved limbs add a *draw*/corpus the row now counts as ONE case each — `P-IM-44` `+6` near-miss spelling cases,
`P-IM-45` `+12` generated wrong-token draws, `P-IM-47` `+1` frame-injectivity corpus, `P-IM-48` `+1` length corpus,
`P-SM-12` `+2` (the seventh token-byte needle + the seeded content corpus), `P-TP-10` `+1` self-test — and `P-IM-46` is
unchanged at `8`. `P-IM-47`'s `11` (`A-17`'s re-pricing) and the `227`/`164` Σ readings are kept as dated records.
The caps, the register's ids, kinds, `strat:` ids and tags, and every census outside this table are untouched. The
tightest case-to-cap pairings are `P-IM-45` (`35 ≤ 40`) and `P-IM-48` (`44 ≤ 45`) — both still under their caps, so
**no cap moves**.***)*** ***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — the pairing sentence above, and the
`P-IM-48` term `44` in it, are that pass's dated record: in force the pairings are `P-IM-45` (`35 ≤ 40`) beside the two
zero-slack rows `P-IM-44` (`51 ≤ 51`) and `P-IM-48` (`46 ≤ 46`), so **two caps DO move — `P-IM-44` `50 ⇒ 51` and
`P-IM-48` `45 ⇒ 46` — under the user's ruling that the coverage stays and the caps carry it**.***)*** ***(AUTH REMAND ROUND 1, 2026-09-22 — F-6/F-7: the pre-remand
table printed `P-IM-45`'s terms as **`30`** while its own observable named **`10 + (10 × 2) + 10 = 40`** — a row
disagreeing with itself — and `P-TP-10`'s terms as **`53`** while its own observable named a **`132`-pair** sweep — a
row printed in a different unit from the one its sweep is executed in. Both are re-derived here against the
convention above: `P-IM-45` = `10 + 10 + 2 = 22` (its round-4 value is `11 + 10 + 2 = 23`, AUTH-R4-7, the probe limb
following its corpus to **11** forms), `P-TP-10` = `1 + 1 + 2 + 5 + 1 + 1 + 1 = 12` (whose seventh term is the
`StoreError::from_wire` positive control, AUTH-R4-5 — the round-1 chain was arithmetically right and its
**enumeration** was one limb short, which is what the round-4 pass found). **No cap was raised and
no cap was trimmed**; the `terms ≤ cap` relation holds in every row of the re-derived table, and §13.2's element-wise
sum is unchanged at `350`.***)***

**Why two caps are large and one is deliberately loose:** `P-IM-47` and `P-TP-10` are the two rows whose obligations
are **enumerated by the contract itself** (the 64-character charset, the 154-pair sweep), so their caps sit just above
their terms; `P-IM-46`'s obligation is a **structural probe** (cheap in cases, expensive in correctness), so its cap
is priced by the **limb count** and left loose on purpose — a cap that tracked its `8` terms exactly would invite a
"generate more cases to fill the cap" edit, which for this row would add no assurance. **The alternative — trimming a
row's obligations to fit a first-drafted cap — is REJECTED:** a cap exists to bound a corpus, not to shrink a
contract, and each row's obligations are direct transcriptions of §4.3/§5.1/§5.3/§7's clauses (a smaller cap would
have made a clause unassertable). **The second alternative — raising a cap to cover a pair-count the terms printed
as if it were a case count — is ALSO REJECTED here (F-6):** the convention above already fixes the unit, so raising
`P-TP-10`'s cap to `154` would have priced sub-checks as cases and **exceeded the `≤ 100` per-row bound** while
adding no coverage.

***(AUTH GREEN-STAGE FIX, 2026-09-22 — `A-17`: the rationale above is kept verbatim as the dated record, and its
**false half is corrected here.** The false half is the inference *"enumerated by the contract ⇒ priced near the cap"*:
an enumerated obligation is a **sub-check** count (the `64` character positions, the `132`/`154` pairs, the `11`
presentation forms), while a cap is denominated in **cases** — so neither cap "sits just above its terms": in force
`P-IM-47` reads **`12`** against cap **`75`** and `P-TP-10` reads **`13`** against cap **`55`** (§13.1 note 2's table,
§13.2). **The in-force reason those two caps are large:** they are the two rows whose **per-case work** is enumerated
by the contract itself — `64` character positions walked inside ONE charset case, `154` comparisons walked inside ONE
sweep — so each cap is priced by the **obligation's own enumeration** and deliberately left **loose above its case
count**, exactly as `P-IM-46`'s cap is priced by its limb count and left loose. The two refusals above (`trimming a
row's obligations`, `raising a cap to cover a pair-count`) are **unaffected and re-affirmed**, and **no cap moves by
this correction** (`[50, 40, 45, 75, 45, 40, 55]`, `Σ = 350 ≤ 400`). Any clause of `P-IM-47`'s own row that prices
the charset as `64` **cases** is superseded by this correction and by that row's head clause.***)***

**§13.1 note 3 — the two rows that are deliberately NOT here.** (a) **A `P-IM` row asserting the *absence* of
configuration reads** is not written separately: the absence is `P-IM-48`'s **env-read sweep** limb (`1` case of its
terms; the seam has **six items**, not four limbs — AUTH-R2-3 + AUTH-R3-2) **and** `P-TP-6`'s unchanged
witness, and a third home would be a second spelling of one invariant. (b) **A row for the `Cargo.toml` disclosure**
is not written: a manifest line is not a behaviour with a state space — it is §6.1 row 4's obligation and §7.1's
statement, and a "row" for it would carry no generated corpus.

### 13.2 The arithmetic (reproduced from its own terms)

```
P-IM-44 50 + P-IM-45 40 + P-IM-46 45 + P-IM-47 75 + P-IM-48 45 + P-SM-12 40 + P-TP-10 55
  = 50 + 40 + 45 + 75 + 45 + 40 + 55
  = 50 + 40 = 90;  90 + 45 = 135;  135 + 75 = 210;  210 + 45 = 255;  255 + 40 = 295;  295 + 55 = 350
```

**Every term above is §13.1's own cap cell, read off the table — nothing here is copied from another unit's ledger, and
`350` is smaller than every sum in this repo's existing ledger cells only because this unit's reservation is
**seven** ids rather than eight.**
***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — the chain inside the fence above is the pre-amendment
record; **in force the two matrix rows' caps carry their `+2` matrix cases each** (`NON_EXEMPT_ROWS` `20 ⇒ 21`, so
`20 × 2 = 40 ⇒ 21 × 2 = 42` cases per row ⇒ `P-IM-44` `50 ⇒ 51` and `P-IM-48` `45 ⇒ 46`), which is the ONE new
reading of this clause. The re-derived chain:***

```
P-IM-44 51 + P-IM-45 40 + P-IM-46 45 + P-IM-47 75 + P-IM-48 46 + P-SM-12 40 + P-TP-10 55
  = 51 + 40 + 45 + 75 + 46 + 40 + 55
  = 51 + 40 = 91;  91 + 45 = 136;  136 + 75 = 211;  211 + 46 = 257;  257 + 40 = 297;  297 + 55 = 352
  = 352  ≤ 400  ✔      and every cap ≤ 100  ✔ (max 75)
```

***(`352` remains smaller than every sum in this repo's existing ledger cells, `352 ≤ 400` holds, max `75 ≤ 100`
holds, and the two moved caps are `P-IM-44`'s and `P-IM-48`'s — the two rows whose matrices walk the non-exempt
partition. The five unmoved caps are `40, 45, 75, 40, 55`; the superseded `350` chain above the fence is kept as the
dated record.***)***

***(AUTH REMAND ROUND 1, 2026-09-22 — F-6/F-7 re-print: the cap vector is re-read element-wise from §13.1's own
table, and every cap cell is **unchanged** from the pre-remand draft (`P-IM-44`…`P-TP-10` = `50, 40, 45, 75, 45, 40,
55`), so the sum is re-printed rather than moved:***

```
P-IM-44 50 + P-IM-45 40 + P-IM-46 45 + P-IM-47 75 + P-IM-48 45 + P-SM-12 40 + P-TP-10 55
  = 50 + 40 = 90;  90 + 45 = 135;  135 + 75 = 210;  210 + 45 = 255;  255 + 40 = 295;  295 + 55 = 350
  = 350  ≤ 400  ✔      and every cap ≤ 100  ✔ (max 75)
```

**What moved is the TERMS column (§13.1 note 2's re-derived table: `42, 22, 8, 73, 43, 24, 12` as round 1 left it;
**in force after round 4 it reads `43, 23, 8, 74, 43, 24, 12`** — AUTH-R4-3 (+1 ordering limb), AUTH-R4-7 (+1 probe
form), AUTH-R4-2 (+1 signature/error-channel check), AUTH-R4-5 (the seventh term made explicit; its **12** was already
printed) — so `43 + 23 + 8 + 74 + 43 + 24 + 12 = 227 ≤ 350`, every term `≤` its own cap, and **still no cap moved**),
not a cap** — see
that note's own marker for why no cap was raised and why the convention, not the number, was the defect.***)***

***(AUTH GREEN-STAGE FIX, 2026-09-22 — `A-17`: the **executed** Σ is re-derived element-wise, because `P-IM-47` is
re-priced to §13.1 note 2's convention (its `64` charset checks become sub-checks inside ONE charset case). The `227`
chain printed above is the round-4-time record, not the in-force figure:***

```
P-IM-47 re-priced: the 64 charset checks are sub-checks inside ONE charset case  ⇒  74 - 64 + 1 = 11
the in-force executed terms: 43, 23, 8, 11, 43, 24, 12
  = 43 + 23 = 66;  66 + 8 = 74;  74 + 11 = 85;  85 + 43 = 128;  128 + 24 = 152;  152 + 12 = 164
  = 164  ≤ Σ caps = 350 ≤ 400  ✔      every term ≤ its own cap  ✔      max cap 75 ≤ 100  ✔
```

**Every term but `P-IM-47`'s is unmoved, and no cap moves** (`[50, 40, 45, 75, 45, 40, 55]`, `Σ caps = 350`) — the
chain above is the layer's **executed** Σ in the convention's own unit (§13.1 note 2's table, §13.5 item 2's pinned
literal, §15's executed-terms row, §16.5).***)***

***(AUTH GREEN-STAGE RECONCILE, 2026-09-22 — the corpora WIDENED, and the executed Σ re-derived element-wise to the
runtime counts: the six rows other than `P-IM-46` gain the owed negative generators, `P-IM-47`'s tenth limb is its
frame-injectivity corpus, and the in-force executed terms read `49, 35, 8, 12, 44, 26, 13`. The `227` chain and the
`164` chain printed above are the dated records of the round-4 pass and of `A-17` respectively — they reproduce from
their own terms and are NOT the in-force figure:***

```
P-IM-44 + 6 near-miss spelling cases (40 + 1 + 1 + 1 + 6)
P-IM-45 + 12 generated wrong-token draws (12 + 11 + 10 + 2)
P-IM-47 + 1 frame-injectivity corpus (11 + 1)
P-IM-48 + 1 generated length corpus (20 + 20 + 1 + 1 + 1 + 1)
P-SM-12 + 2 (the seventh token-byte needle + the seeded content corpus)
P-TP-10 + 1 one-site instrument self-test (12 + 1)
P-IM-46 unchanged at 8
the in-force executed terms: 49, 35, 8, 12, 44, 26, 13
  = 49 + 35 = 84;  84 + 8 = 92;  92 + 12 = 104;  104 + 44 = 148;  148 + 26 = 174;  174 + 13 = 187
  = 187  ≤ Σ caps = 350 ≤ 400  ✔      every term ≤ its own cap  ✔      max cap 75 ≤ 100  ✔
```

**The per-term cap checks, read element-wise:** `49 ≤ 50`, `35 ≤ 40`, `8 ≤ 45`, `12 ≤ 75`, `44 ≤ 45`, `26 ≤ 40`,
`13 ≤ 55` — **every case ≤ its own cap, and the two tightest pairings are `P-IM-45` (`35` against `40`) and `P-IM-48`
(`44` against `45`)**. **No cap moved** (`[50, 40, 45, 75, 45, 40, 55]`, `Σ caps = 350 ≤ 400`, max `75 ≤ 100`).***)***

***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — the AUTH GREEN-STAGE RECONCILE paragraph and its fence
directly above are that pass's dated record, and **the two matrix rows' caps move with their terms in this
amendment**: the per-term cap checks in force read **`51 ≤ 51`, `35 ≤ 40`, `8 ≤ 45`, `12 ≤ 75`, `46 ≤ 46`, `26 ≤ 40`,
`13 ≤ 55`**, the executed terms are **`51, 35, 8, 12, 46, 26, 13`** (`Σ = 191`), and `Σ caps` is **`352`** with the
vector `[51, 40, 45, 75, 46, 40, 55]` (`350 ≤ 400` above is kept as the superseded record). The two tightest pairings
in force are `P-IM-45` (`35 ≤ 40`) beside the two zero-slack rows `P-IM-44` (`51 ≤ 51`) and `P-IM-48` (`46 ≤ 46`); max
`75 ≤ 100` is unmoved.***)***

**§13.2 note 1 — the register is at its ceiling, and the ceiling is SEVEN.** §13.1's table carries **seven** rows:
`P-IM-44`, `P-IM-45`, `P-IM-46`, `P-IM-47`, `P-IM-48` (**5** IM) + `P-SM-12` (**1** SM) + `P-TP-10` (**1** TP) =
**7** rows, i.e. `5 + 1 + 1 = 7` ✔ — **the reserved id block used in full and no id outside it claimed.** The brief's
*"≤ 8 rows"* is the **repo-wide** cap (every precedent register is `≤ 8`: `A1` 7, `A2` 8, `D-D1` 8, U5 8, U6 6); this
unit's **id reservation is seven ids** (`P-IM-44`…`P-IM-48`, `P-SM-12`, `P-TP-10`), so **seven rows is this unit's
ceiling**, and a reader who counts **eight** has counted the brief's cap rather than this file's reservation.

**The arithmetic, re-derived from the table's own seven rows:**

```
P-IM-44 50 + P-IM-45 40 + P-IM-46 45 + P-IM-47 75 + P-IM-48 45 + P-SM-12 40 + P-TP-10 55
  = (50 + 40 + 45 + 75 + 45) + 40 + 55
  = 255 + 95
  = 350  ≤ 400  ✔
```

***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — the fence above is the pre-amendment record; **in force
`P-IM-44` reads `51` and `P-IM-48` reads `46`**, so the same chain re-derives to `(51 + 40 + 45 + 75 + 46) + 40 + 55 =
257 + 95 = 352 ≤ 400`. The head of §13.2 above is this arithmetic's ONE home and prints the full chain; this note
points at it rather than printing a second copy.***)***

- **Σ caps = `352 ≤ 400`** ✔ (reproduced from the row terms above, not copied — **the `350` in the fence is the
  pre-amendment record: `U5-INDEX-AVAILABILITY` moved `P-IM-44` `50 ⇒ 51` and `P-IM-48` `45 ⇒ 46` with their `+2`
  matrix cases each**, so `51 + 40 + 45 + 75 + 46 + 40 + 55 = 352`).
- **Every row ≤ 100** ✔ (max **75**).
- **Kind tally: `IM × 5 · SM × 1 · TP × 1 = 7` rows** — the reserved space exactly
  (`P-IM-44…P-IM-48` = 5 ids, `P-SM-12`, `P-TP-10`). **No `F-` row, no §6/FS-n row, no eighth kind.**
- **Caps and executed counts are kept in separate constants** (§13.4 item 2), so no budget guard is a
  constant-vs-constant tautology.
- **Per-row cap rationale:** the **five IM** rows carry stateful matrices — the 20-row coverage matrix, the 10-way
  byte-identity matrix, the comparator's limb set, the lifecycle corpus (the largest in **enumerated obligations**,
  **not** in *cases* — AUTH GREEN-STAGE FIX, 2026-09-22, `A-17`, superseding *"the largest"* as written: a
  64-character charset corpus walked **inside ONE case**, × round-trip + the frame bytes + the residence sweeps ⇒
  **`12` cases** against the cap **`75`**), and the off/on seam matrices — so each takes a
  large cap; the **SM** row carries the exempt route's key-set/domain/content-freedom probes (**40**, a smaller but
  still stateful matrix); the **TP** row carries a one-site count plus the **tree-wide `154`-pair sweep**'s
  arithmetic (**55**, the costliest TP of this file, because the sweep is `7 × 22` — executed as **one case** with
  `154` sub-checks, §13.1 note 2).

### 13.3 The `tag` and `strat:` id rule

The seven tags (`AUTHIM44`…`AUTHIM48`, `AUTHSM12`, `AUTHPTP10`) are **pairwise distinct** and each is mixed into the
seed through the landed `row_seed(tag) = splitmix64(SEED ^ tag)` discipline; the seven `strat:` ids are **pairwise
distinct** and **no cell BEGINS with its own `strat:` id** (each sits in its own column). No row's tag collides with
an `A1`, `A2`, `U2`–`U6`, `D-D1` or `D-D2` tag (the prefix `AUTH` is this unit's alone).

### 13.4 The execution plan

1. **Seed:** one pinned `SEED` per layer, each row's tag through the landed `row_seed(tag)` discipline
   (`tests/props_u4.rs:40-41`, `props_a1.rs`, `props_a2.rs` precedents). **Tags are pinned in §13.1's table.**
2. **Caps and executed counts in SEPARATE constants** (the U3 layer's H6 rule): the caps are literal constants; each
   row's executed count is accumulated at runtime. **No budget guard is a constant-vs-constant tautology.**
3. **`stop-after-5`:** a row aborts and reports at most **5** distinct counterexamples; its verdict line is
   `[<Property-id>][<Strategy-id>] HELD` / `BROKEN: <≤5 counterexamples>`, followed by
   `[<Property-id>] generated cases: N HELD=true|false`.
4. **Layer tally:** the layer reports **7/7 rows** with a verdict, the **executed** per-row counts,
   `Σ caps = 352 ≤ 400`, and **every row ≤ 100** — held by the witness below. ***(`U5-INDEX-AVAILABILITY` CAP
   AMENDMENT, 2026-09-27 — the `350` this item carried is kept as the dated record; the two matrix rows' caps moved
   `50 ⇒ 51` and `45 ⇒ 46` with their `+2` matrix cases each, so the layer's cap sum reads `352`.***)***
5. **Skips are reported, never silent** (the `U4_SKIPPED_*`/`A2_SKIPPED_*` precedent): a generated instance that is not
   executable under the contract (e.g. a live-HTTP instance inside a lib-level row) is **counted and printed**, never
   silently dropped. **A *"skipped"* instance is still an executed case for the budget** (§13.1 note 2's convention:
   a case is one generated instance the row counts) — a row that skipped half its corpus must not report the other
   half as its count.
6. **The live halves are NOT this layer's:** the spawn-observable criteria are **`R-L10`**'s (§9.2), and
   `P-IM-44`'s and `P-SM-12`'s live halves are *named* in their observables so the layer knows where the boundary is
   (the `R-L4`/`R-L9` split precedent).

### 13.5 The 9th budget-discipline witness — **OWED BY THIS UNIT**

***(DOC-REVIEW gate, gates 7+8 CONSOLIDATED, 2026-09-27 — **IN FORCE THIS WITNESS HAS LANDED AND RUNS GREEN: `tests/props_auth.rs` carries it beside the seven register rows, and the executed target reports all seven rows `HELD=true` with the seven per-row counts `49 · 35 · 8 · 12 · 44 · 26 · 13` and the witness's pinned literal `187`.** The `OWED` in this heading is the spec-time record and is kept as that, per this file's discipline; `props_auth`'s own run is the instrument, and the gate-5 report's §2 quotes it (`running 8 tests … ok. 8 passed; 0 failed`). The witness's obligations as this section states them — the pinned literal, the per-row cap checks, the `≤ 100` max-cap check and the Σ chain — are unmoved and are exactly what the target asserts. ***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — the per-row counts and the pinned literal in this DOC-REVIEW marker are that pass's dated record. In force the counts are `51 · 35 · 8 · 12 · 46 · 26 · 13` and the pinned literal is `191`, because the two matrix rows each gained `+2` cases (`NON_EXEMPT_ROWS` `20 ⇒ 21`); the witness's own `pinned_caps` vector and `AUTH_CAP_TOTAL` literal moved with them to `[51, 40, 45, 75, 46, 40, 55]` / `352`.***)***

1. **The obligation, in terms:** a **9th** budget-discipline witness, in the shape of the **eight** existing ones —
   `u2`/`u3`/`u5`/`u6_layer_budget_discipline` (`tests/props_gnosis_server.rs`), `u4_layer_budget_discipline`
   (`tests/props_u4.rs`), `d1_layer_budget_discipline` (`tests/props_dd1.rs`), `a1_layer_budget_discipline`
   (`tests/props_a1.rs`) and `a2_layer_budget_discipline` (`tests/props_a2.rs`). **None covers this unit.**
2. **Its home and spelling (pinned here; the TestWriter lands it):** a `#[test] fn auth_layer_budget_discipline()`
   in **`tests/props_auth.rs`**, asserting: **`caps.len() == 7`**; the **exact cap vector**
   `[51, 40, 45, 75, 46, 40, 55]` element-wise (so a later edit cannot move one cap without moving the arithmetic);
   **`Σ caps == 352`** as a **literal**; **every cap ≤ 100**; every **executed** count `> 0` and
   `≤ its own row's cap`; and the **executed Σ** against a pinned literal (the U4/A1/A2 form, so a corpus edit fails
   on a literal instead of agreeing with itself). ***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — the vector
   and the sum in this item were `[50, 40, 45, 75, 45, 40, 55]` and `350`; the two matrix rows' caps moved
   `50 ⇒ 51` and `45 ⇒ 46` with their `+2` matrix cases each, and the superseded pair is kept as the dated record. The
   witness's shape is unchanged — only the two constants and the witness's own `pinned_caps` / Σ literals moved with
   them, as `tests/props_auth.rs` carries.***)*** **The executed counts are counted in the unit §13.1 note 2 fixes
   (cases, with sweeps as one case)**, so a row with a `154`-pair sweep reports `1` for that sweep — and the pinned
   literal must be the case count, not the pair count, or the witness would price sub-checks as cases. **The same unit
   applies to a charset: `P-IM-47`'s `64` charset checks are sub-checks inside its **one** charset case, so that row
   reports `12` (AUTH GREEN-STAGE FIX, 2026-09-22 — `A-17`, which re-priced `74 ⇒ 11`; **AUTH GREEN-STAGE RECONCILE,
   2026-09-22 — §16.6, which adds the row's tenth limb, the frame-injectivity corpus**, whose
   `C(8,2) = 28` pair legs are sub-checks inside that one case).** **The pinned literal the executed Σ is compared against
   is therefore the layer's executed Σ in force, which reads `191`** — `51 + 35 + 8 + 12 + 46 + 26 + 13 = 191` (§13.2's
   element-wise chain: `51 + 35 = 86; 86 + 8 = 94; 94 + 12 = 106; 106 + 46 = 152; 152 + 26 = 178; 178 + 13 = 191`;
   **the `187` this literal read before `U5-INDEX-AVAILABILITY`'s two matrix rows gained their `+2` cases each is that
   window's dated record, and the `164` it read before the corpora were widened is the earlier one**), every term `≤` its
   own cap, `Σ caps` now **`352`** — and the tightest pairing is `P-IM-45` (`35 ≤ 40`), with `P-IM-44` (`51 ≤ 51`) and
   `P-IM-48` (`46 ≤ 46`) priced to zero slack. ***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — this item's
   superseded reading was the pinned literal `187` (`49 + 35 + 8 + 12 + 44 + 26 + 13`) with `Σ caps` still `350` and
   the tightest pairings `P-IM-45` (`35 ≤ 40`) and `P-IM-48` (`44 ≤ 45`); kept as the dated record, and the cap vector
   in force is `[51, 40, 45, 75, 46, 40, 55]`.***)***
3. **What it must NOT assert:** no other unit's cap total (the `D1_BINARY_TOTAL_OTHER_TERMS` discipline — a binary
   total is a **sum** of per-unit layers); and **`AUTH`'s `Σ caps` does NOT join the `1592` binary ledger** (the `A1`/
   `A2` position exactly: **`AUTH` owes zero edits to `tests/props_dd1.rs`'s ledger cells**). **If a later unit's
   same-unit pass chooses to admit this layer into the binary ledger, that ledger is the supervisor's.** ***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — the two clauses above name `AUTH`'s `350`; the figure in force is
   `352` and the PIN is unmoved. Re-derived from the tree: the `1592`'s five terms are D-D1's `400` plus the p2 side's
   `400 + 127 + 355 + 310` (`tests/props_dd1.rs`'s `sum + D1_BINARY_TOTAL_OTHER_TERMS == 1592`, with
   `D1_BINARY_TOTAL_OTHER_TERMS = 400 + 127 + 355 + 310`), and this layer is **no term of that sum** — so `1592` and the
   p2-side `1192` are unmoved by raising `AUTH`'s own cap sum `350 ⇒ 352`, and zero edits are owed to `props_dd1.rs`.***)***
4. **The ids it pins:** `P-IM-44`…`P-IM-48`, `P-SM-12`, `P-TP-10` — the **seven** of §13.1, no eighth and no alias.

---

## 14. Residuals — what the gate record left under-pinned, what this file had to decide, and what cannot be measured

| # | residual | disposition |
| --- | --- | --- |
| **1** | **R-A, the pipe exposure.** A launcher that redirects the child's stdout to a world-readable file **leaks the token** — *"an operator-visible leak, invisible to the test suite"*. **Second trigger form of the same class (N-3): an interactive start with no redirection** prints the line to the **operator's terminal**, whence it enters the emulator's **scrollback buffer**, any active session log (`script(1)`, a logging multiplexer) and any screen share. | **ACCEPTED by the user, documented here and in §3.4 (both trigger forms); the `0600` remedy is refused as costlier (§3.2).** Not mitigated. **No test can detect either form** (the launcher/the terminal is outside this repo). The **consumer-side** mitigation is §10 clause 1's never-log/never-echo list. |
| **2** | **The spawned bin's own `401` is not *directly* assertable from `tests/`.** The bin enforces on every boot (§8.3), so `R-L10` **can** assert the spawn-observable matrix — but **this spec's §13 is lib-level**, and the bin's handlers are `[[bin]]`-private (the `P-TP-3` F8 precedent). **AUTH-R3-1 removes the renderer half of this residual:** the `401` body is rendered by a **lib-visible** fn in `src/auth.rs` (beside the layer, §5.3/§6.1 row 1), so the bytes the lib-level matrix asserts are the **same** bytes the bin serves — the bin has **no** renderer for this code, and only the bin's *route set* (not its renderer) stays `[[bin]]`-private. The pre-remand reading — a bin-private renderer beside `resync_required_response` — is kept as the dated record. | **Disclosed, and homed:** the **on path's** matrix is `P-IM-44`/`P-IM-48`'s — run over the **TEST-OWNED router** (F-4: `route_bijection()` + stub handlers, wrapped by the **one** wrapper entry point, §4.4), and the *"the bin's own router is wrapped, outermost, once"* half is `P-IM-44`'s **bin source-text sweep**; the **spawn** half is `R-L10`'s (§9.2 (ii)–(v)). If `R-L10`'s live pass is not run, the bin's `401` bytes are **assumed** rather than observed — **the assumption is now about the *route set*, not about the renderer, which is the one spelling both halves name.** **Two halves, one spelling:** the wrapper *and* the renderer are the same lib items the bin calls. |
| **3** | **The fail-closed arms are not spawn-reachable on the landed bin.** Trigger 1 (a declared-but-unusable secret) cannot occur on the bin (the token is 32 bytes by construction, §8.3); **trigger 3 (a CSPRNG `Err`, F-3) cannot be induced on a healthy host**; trigger 2 (a failed hand-over write) requires a broken stdout. | **Pinned at the lib seam (`P-IM-48` and `P-IM-47`'s `Err`-arm limb), where all three arms are deterministic, and disclosed here.** **Trigger 1's drivable home is the CONSTRUCTOR's `Err` (AUTH-R4-1, adjudicated):** `try_from_declared_bytes` on an empty / not-`32` slice ⇒ `Err(TransportAuthError::UnusableToken)` is **the asserted arm** — its input is constructible **only** because of AUTH-R3-2's fallible, lib-visible constructor (the seam's item **(2)**, per §0's SEAM-ITEM NUMBERS pin), which is the reason this row can be discharged rather than asserted around. The **wrapper's** `Err(TransportAuthError::UnusableToken)` return is a **DEFENSIVE GUARD — retained, unreachable by construction on every landed path** (no landed path can hand the wrapper an unusable token, and the bin's `Err => exit(1)` arm is the same guard), so **no case asserts it as a reachable arm**: it is asserted **by source text** as the pinned call **shape** (`P-IM-44`'s limb (c)) and nothing more. Trigger 3's arm is item (3) `generate_declared_secret`'s `Err`, **whose instrument is a source-text assertion (AUTH-R3-4(b)) — no failure-injection seam is added**; trigger 2's is item (4) `write_secret_line`'s, handed a failing writer. A spawn-level arm would need an injectable writer **and** an injectable entropy failure in the bin — two second homes for one decision, and **refused** on that ground. |
| **4** | **"Constant-time" is asserted STRUCTURALLY, not by measurement.** | **Decided in §4.3 with the rejected alternative and its cost.** A timing test is rejected as dishonest at this scale (§12 item 5 forbids it). |
| **5** | **The per-request fail-closed state ("auth ON and the process holds no token") is unreachable on any landed path.** | **Pinned as a clause (§8.1's third bullet) with its obligation, and disclosed as unexercised.** The landed layer always holds a token when installed. |
| **6** | **The consumer's half — the `EventSource`→fetch switch, the re-handshake rule and the fallback distinction — has NO engine-side proof.** | **Owed to the consumer by §10 clauses 3–5 and filed as an upstream ask (§11 row 3).** The engine cannot test the shell's reader; §9.2 note 2 states the boundary. |
| **7** | **The token in `R-L10`'s own artifacts.** A live report that prints the token (e.g. in a failure message) would violate §7.4 **in the test suite**. | **A red-set obligation, stated so it is not discovered late:** the live/battery targets must **redact** the token in any failure output, and the `R-L10` criterion (vi) sweeps for it. Any recorded token is a **defect**, not a convenience. |
| **8** | **`Cargo.lock`/`Cargo.toml` change is a manifest edit** — the repo's gates run `build`/`clippy`/`fmt`, and a lockfile move would be visible. | **Disclosed, at the level this file can establish:** the **lock** carries `getrandom 0.2.17` and `0.4.3` (§2.8, `Cargo.lock:407-408`/`:418-419`), so `getrandom = "0.2"` adds **no new locked source and no version move**, and `Cargo.lock` gains **one** dependency edge (`gnosis → getrandom 0.2.17`). **The BUILD-level resolution** — that the direct line resolves to that same `0.2.17` and not to a freshly fetched patch — is **the Implementer's confirmation**, and this file does not claim it (N-4): the Implementer must confirm the lock delta is exactly one edge and no version change. |
| **9** | **The order in which `AUTH` lands relative to other units matters and is not this file's to choose.** | **Stated:** the gate record's ordering clause (`:97`) + §9.3 note 2. **Its instrument is OUT OF TREE (F-14):** the `R-L9` re-run is a **live-runner obligation** (the driver that owns the spawn), plus the **re-run marker** in the battery artifact — **neither is dischargeable by a `tests/` edit**, so a landing pass that only adds the token read to `R-L9`'s helper has left the re-run owed. |
| **10** | **A numeric residual: the spawn blast radius.** The change-analysis says **9** spawn helpers are in the radius; this pass measured **16 spawn sites across 10 test files** (§2.7: **11** helper-resident + **5** inline; `blind_a1_authorship_provenance_greens.rs:1976` **excluded** as a test-binary re-exec). ***(DOC-REVIEW gate, gate 7+8 CONSOLIDATED, 2026-09-27 — IN FORCE the census is **17** bin-target sites over **11** test files (**12** helper-resident + **5** inline), the blind set's own driver `tests/blind_auth_transport_greens.rs:679` added by gate 5; §2.7's dated marker is that correction's home, and the `16/10` above is the spec-pass record.)*** | **Both figures are recorded; the measured `16/10` is used for the edit list (§6.2 row 12, §15) and the gate's `9` is kept as its dated record.** The `9` may count **distinct helper names** or exclude some site class — **this file could not reproduce that criterion and does not claim the difference's cause.** What it *can* state is that `9` is **not** the count under the criterion *"sites whose `Command::new` targets the bin"*, which is `16` (in force **`17`**); and **the pre-remand `12 helpers / 12 sites` was wrong** (it undercounted the five inline `blind_dd1_*` spawns and wrongly folded the `a1` re-exec in). |
| **11** | **The route-class phrasing.** The brief and the change-analysis speak of *"five route classes"*; §2.5 shows five **request-encoding** classes over **20** rows **plus** the one exempt row. | **Re-derived and pinned in §2.5 with the arithmetic (`11 + 4 + 1 + 2 + 2 = 20`, `+1 exempt = 21`).** A "five" taken over the 21 rows would not reproduce. |
| **12** | **The `message`'s wording is unpinned on purpose** (§5.1/§5.2): the contract pins its **constancy** and its **forbidden contents**, not its bytes — while the *frame* of the hand-over line and the *code* are pinned byte-exactly. | **Decided, with the reason:** the message is renderer detail (the G4 precedent), and pinning it would make an operator-facing sentence a contract token; the **anti-oracle** requirement is carried by **equality**, not by wording. |
| **13** | **A DIVERGENCE from the gate record, recorded rather than left silent: the `P-TP-3`-extension the record anticipated is NOT part of this unit's landing (F-13).** The gate record's `AUTH` row and its `:26` list contemplate the new code reaching `P-TP-3`'s corpus and the §5.5 sixth-column sweeps; `AUTH` instead **extends no `P-TP-3` corpus** (§6.2 row 11, §6.3 cell 2). | **The reasoning is right and the divergence is deliberate, but the silence is not** — hence this row: `P-TP-3`'s corpus is `DecodeError`-**typed** (`tests/props_gnosis_server.rs`'s `in_domain`), and §1 rules that `unauthenticated` is **not** a `DecodeError`, so a sixth member is not merely unwise but **unspellable** in that corpus (F-5's finding, measured twice over in §6.2 rows 6/8). **What IS landed** is the code's disjointness in the **spelling space** (rows 5/6/9/10) plus the unchanged five-input totality assertions. **Disposition:** recorded here as a dated residual; the amendment pass that touches `p2` §7.2/§9.5.1 (§6.3 cell 2) **must** state it, so a later reader comparing the record with the landing sees a decision rather than a miss. |

---

## 15. Census and cross-references (each figure reproduces from its own terms)

| figure | value | its own terms |
| --- | --- | --- |
| the token's entropy | **32 bytes** | the hand-off's pinned size (§3.1, §7.1) |
| the token's wire form | **64 lower-case hex characters** | `32 × 2 = 64` (§7.2) |
| the hand-over lines per boot | **1** | written and flushed once, before the bind (§3.3) |
| the enforced route rows | **20** | `11 + 4 + 1 + 2 + 2` (§2.5) |
| the exempt route rows | **1** | `GET /engine/status` (§2.5, §4.2) |
| the route table | **21 — unmoved** *(**`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — the AUTH-era split reads **`22` rows / `21` non-exempt** in force; *unmoved by the auth layer* is the clause and it holds)* | `20 + 1 = 21` *(→ `21 + 1 = 22` rows, `20 + 1 = 21` non-exempt)*; `route_bijection()` unchanged by `AUTH` (§1, §2.2) |
| the live `router()` `.route()` calls | **18 — unmoved** *(**`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — **`19` `.route(` calls ⇒ `22` `(verb, path)` rows** in force: `src/bin/gnosis_server.rs:1042-1081` over `src/server.rs:86-126`; *unmoved by the auth layer* is the clause and it holds)* | the measured call sites ⇒ 21 `(verb, path)` rows: **8** CRUD-registrations (**11** CRUD rows) + **3** U4 + **4** `A2` + **3** non-CRUD/non-U4/A2 (`/rag/query`, `/rag/stream`, `/engine/status`) = `8 + 3 + 4 + 3 = 18` calls, and `11 + 3 + 4 + 3 = 21` rows ✔ (§2.1, §2.2). **The pre-`A2` `14` is kept only as that dated record** |
| `ENGINE_ENDPOINTS` rows | **11 — unmoved** | no new `CrudMethod` (§1) |
| the §5.5-**family** transport codes | **5 ⇒ 6** | the five decode codes + `unauthenticated` (§5.3; the family, **not** the tree) |
| the tree-wide transport codes | **6 ⇒ 7** | `5` (§5.5) + `1` (`resync_required`) + `1` (`unauthenticated`) (§2.4, §5.3) |
| the disjointness sweep (tree-wide, the row that asserts it) | **`7 × 22 = 154` pairs** | 7 spellings × the 22-row §11 map (§5.3, §13.1 `P-TP-10`) — **executed as ONE case with 154 sub-checks** (§13.1 note 2) |
| the family disjointness sub-sweep | **`6 × 22 = 132` pairs** (this unit's own new pairs: **`1 × 22 = 22`**) | the 6 family codes × the 22-row §11 map (§5.3, §6.2 row 14) — **one case, 132 sub-checks** |
| §11 rows / `code_table()` rows | **22 / 22 — unmoved** | `P-TP-10` (§13.1) |
| `StoreError` variants | **22 — unmoved** | `P-TP-10` (§13.1) |
| the `server_status` arms | **22 — unmoved — and none is `401`** | the match's own arms in order (§5.3, N-1): **three** `404`s, not two |
| the request-decode domain | **5 variants — unmoved** | `unauthenticated` is not a `DecodeError` (§1, §5.3) |
| the `DecodeError` variants in total | **10 — unmoved** (5 request-decode + 5 response/SSE-side, **with no wire spelling**) | `src/wire/decode.rs:10-32`; §5.3's F-10 note |
| the new `DecodeError` variants | **0** | §5.3 alternative (i), rejected |
| the new §11 rows | **0** | §5.3 alternative (ii), rejected |
| the new configuration reads | **0** | the closed set stays **FIVE** (`1` `args()` + `4` `var(…)`, §2.3) |
| the `P-TP-6` witness edits | **0** | `RT(1)`'s counts (`1`/`4`) unmoved (§2.3) |
| the new dependencies | **0 sources; 1 manifest line** | `getrandom = "0.2"` ⇒ the locked `0.2.17` (§2.8, §7.1); the build-level resolution is the Implementer's confirmation (§14 item 8) |
| the new public lib seam items | **6** | **the seam of §13.1 `P-IM-48`, counted and spelled (AUTH-R2-3 + AUTH-R3-2 + AUTH-R4-2), in the canonical numbering of §0's SEAM-ITEM NUMBERS pin (AUTH-R4-4):** **(1)** the token type `AuthToken` (`pub struct`, opaque) + **(2)** the fallible, lib-visible constructor `pub fn try_from_declared_bytes(bytes: &[u8]) -> Result<AuthToken, TransportAuthError>` (AUTH-R3-2; the generator calls it internally, so the product of generation satisfies it and the **one** generation site is preserved, while a `cargo test` target can build trigger 1's input directly — **and its `Err` is trigger 1's drivable home, AUTH-R4-1**) + **(3)** the generator `pub fn generate_declared_secret() -> Result<[u8; 32], TransportAuthError>` (**lib-visible and callable**: the bin calls it, a test draws two tokens through it) + **(4)** the hand-over helper `pub fn write_secret_line<W: std::io::Write>(writer: &mut W, token: &AuthToken) -> Result<(), std::io::Error>` (**writer type and error channel named**; lib-visible) + **(5)** the comparator (**module-private by design**, asserted by its structural probe) + **(6)** the one wrapper `pub fn wrap_with_transport_auth(app: axum::Router, token: AuthToken) -> Result<axum::Router, TransportAuthError>`, one module (§6.1 row 1); the lib also owns the **`401` renderer** (AUTH-R3-1), which is the layer's own code path rather than a further entry point. **The wrapper's own error type** `TransportAuthError { UnusableToken, CspRngUnavailable }` is **part of items (2), (3) and (6)'s signatures** (one variant per refusal class: `UnusableToken` = trigger 1, `CspRngUnavailable` = trigger 3), **not** a seventh item — §6.1 row 1 prints the same six. **The visibility rule and its REJECTED reading (AUTH-R4-2):** items (1)–(4) and (6) are **lib-visible and re-exported**; *"the generator and the hand-over helper may be module-private"* is **refused**, and its cost is the three cells that require the call (§6.1 row 2(b): the bin calls the generator; §7.5: a test draws two tokens through it; `P-IM-47`: a capture-buffer round trip and a failing-writer arm). **The one-home/one-reading check this figure implies:** the **constructor** is item **(2)**; the **generator** item **(3)**; the **hand-over helper** item **(4)**; the **renderer** is §5.3's row 6 and §6.1 row 1's lib cell; the **error type** is §4.4's code block and this row; and no cell counts the renderer as an item, the error type as an item, or the **wrapper as "(5)" / the constructor as "(6)"** (that round-2-time numbering is the dated record at §0) |
| the wrapper's error type | **2 variants — one per refusal class** (`UnusableToken`, `CspRngUnavailable`) | `pub enum TransportAuthError { UnusableToken, CspRngUnavailable }` — the seam's **only** error channel (§4.4, AUTH-R2-1 + **AUTH-R4-1/R4-2**); `UnusableToken` is **trigger 1's** class (its drivable home is the **constructor's** `Err`; the wrapper's own `Err` return is the **DEFENSIVE GUARD**, retained and unreachable by construction) and `CspRngUnavailable` is **trigger 3's** (the generator's `Err`); it is **lib-visible** (a `cargo test` target names it), **unit-variant** so it carries **no** token material, and **not** a seventh seam item (it is the signature half of items (2), (3) and (6)) |
| the wrapper's production call sites in the bin | **1** | `match gnosis::wrap_with_transport_auth(router(store), token) { Ok(app) => app, Err(_e) => <refusal> }` at step 14b (§4.4, §6.1 row 2) — the **fallible** shape (**AUTH-R2-1**), whose `Ok` arm is the one router `axum::serve` receives, and whose `Err` arm is the **DEFENSIVE GUARD — retained, unreachable by construction** (AUTH-R4-1). **The `token` this call consumes is move 2's constructor output, and because it is consumed by value the hand-over's argument is a SECOND derivation of the same declared bytes (AUTH GREEN-STAGE FIX, 2026-09-22):** the call count stays **1**, the generation site stays **1** and the encode site stays **1**, and the bin's `try_from_declared_bytes` occurrences read **2 — one before this call, one after it** |
| **the boot's five-move order, and its instrument** | **`generate` → `construct/validate` → `wrap` → `hand-over` → `bind`** (AUTH-R4-1), with the invariant *no token line before the wrap succeeds; the refusal (the constructor's `Err`) precedes the hand-over and the bind*, and the hand-over's own value **re-derived from the same declared bytes** so the wrapper's by-value consumption cannot break the shape (AUTH GREEN-STAGE FIX, 2026-09-22 — §4.4's block) | the **instrument is `P-IM-44`'s limb (c)/(d)**: a **source-text needle-position assertion over the bin**, checking the textual order of `generate_declared_secret` → `try_from_declared_bytes` → `wrap_with_transport_auth` → `write_secret_line` → `TcpListener::bind`, with the bind last and no token-line write before the wrap (§8.3, §13.1 `P-IM-44`, AUTH-R4-3) — and, since the constructor occurs **twice** in the bin, the needle is positioned by its **FIRST** occurrence (before the wrap), the second (the hand-over's re-derivation) lying after the wrap and before `write_secret_line`; one instrument, one home; the round-3-time four-move and pre-remand three-move spellings are dated records at §8.1/§8.3 |
| the lib-level ON/OFF matrices' router | **test-owned** | `route_bijection()`'s 21 rows *(**`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27: **22** in force)* + stub handlers + the real `health()` for the exempt row (§4.4) |
| the presentation failures | **11** | §4.6's list (missing, empty, whitespace, scheme-only, non-`Bearer`, two spaces, trailing space, wrong length, upper-case, wrong token) **plus the repeated (multiple) `Authorization` values form** — `P-IM-45`'s corpus, AUTH-R4-7 |
| the exempt-path variants | **1 exempt spelling + 5 near-misses** | `GET /engine/status` (query ignored) vs `/engine/status/`, `/Engine/Status`, `/engine/statuses`, `//engine/status`, a dot-segment spelling (§4.2 (d), N-2) |
| the `src/` cells | **6 (5 edits + 1 non-change pin) — the ONE home of this number** (AUTH-R2-2) | §6.1's **four** edit row-entries name **five** distinct `src/`/manifest cells — (**1**) `src/auth.rs` (row 1: the six-item seam **including the `401` renderer** — AUTH-R3-1 moved the renderer **into** this cell, and AUTH-R3-2 added the fallible constructor **inside** it), (**2**) `src/lib.rs`, its crate-root re-export (row 1's second file), (**3**) the bin's step-14b cell (row 2: the generator call, the fallible wrap, the hand-over and the refusal — **one** cell, and after AUTH-R3-1 it holds **no renderer**), (**4**) the bin's doc-comment set (row 3), (**5**) the `Cargo.toml` line (row 4) — **plus** the **1 non-change pin** (§6.1 row 5's `src/server.rs`) = **6 cells**. **Read element-wise:** `4` edit row-entries, **one of which spans two file-cells** ⇒ `4 + 1 = 5` edits, `+ 1` pin = **6**. **§1 item 8, §6.1/§6.2's pinned pointer and §12 item 1 read THIS row** (the number is not re-derived anywhere else) |
| the `tests/` count/corpus edit-targets | **7** | `4` array-literal edits (**row 4** is the compile obligation; rows 7/9/10 string-space) + `1` corpus leg (row 5) + `2` re-derived legs (rows 6/8) across rows 4–10 (§6.2) |
| the spawn sites to edit | **16 sites / 10 files** (**11** helper-resident + **5** inline) — **in force `17` / `11`** (**12** + **5**), the blind set's own driver added; §2.7's dated marker states the correction | §2.7; the gate's `9` is a residual (§14 item 10); the `a1` test-binary re-exec is **excluded**, and so is the **18th** `Command::new` site — `tests/eval_harness.rs:802`, target `CARGO_BIN_EXE_gnosis-eval` (**AUTH-R4-8**: a different binary's spawn, no port, no hand-over line, hence **no token obligation**) — as is the **19th**, the same `gnosis-eval` class; the sweep in force finds **19** `Command::new` matches (`17` bin sites + `1` `a1` re-exec + `1` `gnosis-eval` spawn) |
| the stdout configurations at those sites | **7** `Stdio::null()` + **9** unset (inherited) | §2.7's corrected `Stdio` characterisation |
| the new test targets | **3** | conformance + `props_auth.rs` + blind (§6.2 rows 1–3) — **two of the three are landed (`tests/auth_transport_conformance.rs`, `tests/props_auth.rs`); the blind target `tests/blind_auth_transport_greens.rs` is gate 5's artifact and does not exist yet** (AUTH GREEN-STAGE FIX, 2026-09-22 — `A-16`; **the conformance target's path is CORRECTED to the landed name — `tests/auth_transport_conformance.rs`, the name `Cargo.toml`'s own `AUTH` block carries — the superseded spelling `tests/gnosis_server_transport_auth_conformance.rs` being this cell's dated record; GATE-5 BLIND-SET FIX, 2026-09-22 — `RED-3`/`autg35`, §6.2 rows 1/15**). **The count stays `3`** and the `53 ⇒ 56` arithmetic is unmoved: `53 + 2 = 55` ✔ at the green pass, `55 + 1 = 56` ✔ when the blind target lands |
| test targets | **`53 ⇒ 55` in force; ⇒ `56` when the blind target lands** | the landed suite's `53` + the **two** landed new targets = `53 + 2 = 55` ✔, `+ 1` blind = `56` ✔ (§12 item 6; the superseded `53 ⇒ 56` cell is that item's dated record — AUTH GREEN-STAGE FIX, 2026-09-22, `A-16`) |
| the `docs/` cells | **10** | §6.3's table, renumbered `1`–`10` (**cell 1** carries the F-11 sub-clause `1b`; **cell 10** is the N-6 census home; the F-15 consumer-adoption ask is a clause inside **cell 8**) |
| the register rows | **7** | `P-IM-44`…`P-IM-48` + `P-SM-12` + `P-TP-10` (§13.1, §13.2 note 1) |
| the register kinds | **IM 5 · SM 1 · TP 1 = 7** | `5 + 1 + 1 = 7` (§13.1's own table) |
| `Σ caps` | **`352 ≤ 400`** | `(51 + 40 + 45 + 75 + 46) + 40 + 55 = 257 + 95 = 352` (§13.2). ***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — the superseded terms were `(50 + 40 + 45 + 75 + 45) + 40 + 55 = 255 + 95 = 350`; the two matrix rows' caps moved with their `+2` matrix cases each, and the `350` is kept as the dated record.***)*** |
| max row cap | **`75 ≤ 100`** | §13.1's own table |
| the register's **executed terms** | **`51, 35, 8, 12, 46, 26, 13` — `Σ = 191 ≤ Σ caps = 352 ≤ 400`** | §13.1 note 2's table + §13.2's element-wise chain (`51 + 35 = 86; 86 + 8 = 94; 94 + 12 = 106; 106 + 46 = 152; 152 + 26 = 178; 178 + 13 = 191`); `P-IM-47`'s `64` charset checks sit inside its one charset case (AUTH GREEN-STAGE FIX, 2026-09-22 — `A-17`) and its frame-injectivity corpus is its tenth case (**AUTH GREEN-STAGE RECONCILE, 2026-09-22** — the corpora-widening pass, §16.6); the `227` and `164` readings this figure carried before survive only as §13.2's dated records. **Every case ≤ its own cap — the tightest pairing is `P-IM-45` (`35 ≤ 40`), and the two rows priced to zero slack are `P-IM-44` (`51 ≤ 51`) and `P-IM-48` (`46 ≤ 46`); max cap `75 ≤ 100`** ***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — the superseded reading of this row is `49, 35, 8, 12, 44, 26, 13` / `Σ = 187 ≤ Σ caps = 350 ≤ 400` with the tightest pairings `P-IM-45` (`35 ≤ 40`) and `P-IM-48` (`44 ≤ 45`); the `187`/`350` figures are kept as the dated record, and the two moved rows carry their `+2` matrix cases (`NON_EXEMPT_ROWS` `20 ⇒ 21`).***)*** |
| the new budget witness | **1** (the **9th**) | the eight existing: `props_gnosis_server.rs` ×4, `props_u4.rs`, `props_dd1.rs`, `props_a1.rs`, `props_a2.rs` (§13.5) |
| the consumer-appendix clauses | **6** | §10's own table, at `engine-wire-contract.md` **§14.5** |
| the live-battery rows owned | **1** (**`R-L10`**) | §9.2; §3.6's count moves **`SIX ⇒ SEVEN`** (`1 + 6 = 7`, §9.3) |
| the residuals carried into the contract | **13** | §14's table (items **1**–**13**; item 13 is this remand's F-13 divergence) |
| the alternatives priced and refused, **this unit's own — SCOPED to "the refusals THIS list names"** (**AUTH-R4-6**: the scope is stated once, here) | **15** | §3.2 the `0600` file · §3.2 the socket isolation · §4.3 the timing test · **§4.4 the infallible-constructor reading (AUTH-R2-1: an infallible non-empty `AuthToken` constructor with trigger 1 re-homed to it — REJECTED, its cost printed there)** · **§4.4 the module-private reading of the generator and the hand-over helper (AUTH-R4-2: the pre-remand *"module-private or `pub`"* licence — REJECTED, its cost = the three cells that require the call)** · §5.2 the per-failure-class message · §5.3 (i) a `DecodeError` variant · §5.3 (iii) an existing code reused · **§7.1 the std-only source (`SystemTime`/`Instant`/`RandomState`/stack-address hashing — REJECTED there as impossible or non-cryptographic; the round-4 pass found it priced in §7.1 and absent from this list until now, AUTH-R4-6)** · §7.1 the `getrandom` `0.4` bump · §7.1 the `rand` crate · **§7.1 the `panic`/`expect` `Err` arm (F-3)** · §7.3 the bare token line · **§7.5 the injected-entropy seam (F-17)** · §8.3 the config-gated bin — **`15`** ✔ **re-derived, ONE group per §-home, and reproducing the named total (AUTH-R5-3):** §3.2 **`2`** (the `0600` file + the socket isolation) + §4.3 **`1`** (the timing test) + §4.4 **`2`** (the infallible-constructor reading + the module-private reading) + §5.2 **`1`** (the per-failure-class message) + §5.3 **`2`** ((i) a `DecodeError` variant + (iii) an existing code reused) + §7.1 **`4`** (the std-only source + the `0.4` bump + the `rand` crate + the `panic`/`expect` arm) + §7.3 **`1`** (the bare token line) + §7.5 **`1`** (the injected-entropy seam) + §8.3 **`1`** (the config-gated bin) ⇒ `2 + 1 + 2 + 1 + 2 + 4 + 1 + 1 + 1 = 15` ✔ — **one group per §-home, no entry counted twice and none left outside a group.** **The superseded chain (round 4's) read `2 + 1 + 1 + 1 + 1 + 3 + 1 + 1 + 1 = 12`, `+ 2 = 14`: that `+ 2` re-added two entries already inside the `12`, and the enumeration's §5.3 (i), §5.3 (iii) and §8.3 entries sat in no group, which is exactly the residue AUTH-R5-3 removes** (the pre-remand `9` was `2 + 1 + 1 + 3 + 1 + 1`; round 1's F-3/F-17 added the two §7.1/F-17 refusals and **re-classified §5.3 (ii)** — the §11 23rd row — as the **gate record's** ruling rather than this unit's refusal, which is where it belongs; round 2's AUTH-R2-1 added the §4.4 infallible-constructor refusal, taking `12 ⇒ 13`; **round 4's AUTH-R4-6 adds the §7.1 std-only source, taking `13 ⇒ 14`, and scopes this cell to the refusals printed in it** — the round-4 chain previously landed on **11** because the §7.1 std-only and the §7.3/F-17 entries were counted but the infallible-constructor and module-private entries were not, and this cell is the ONE reading now). **The refused readings this cell deliberately does NOT price, named so the scope is not over-read:** §7.5's *"asserting inequality across two SPAWNED boots"* (rejected there as a live-only instrument and **not** an alternative to a contract clause — it is `R-L10`'s cost discussion) and §4.4's *"the bare-`Router` return"* (the item the round-2 adjudication **removed** rather than a priced alternative to it). |

**Cross-references (by clause, never by edit):** `docs/specs/gnosis.md` **§4.1.4 / §4.6.1 / §11**;
`docs/specs/gr8-enrich-and-shell-auth-review.md` (**§AUTH `:18-26`**, the verdicts row **`:41`**, POST-RECORD UPDATE 1's
**R-A row `:53`**, the sufficiency/status clauses **`:43`/`:56`**, STAGE 4's **`AUTH` row `:70`** and corrections
**6**/**7**/**8**/**9**, the risk register's **R6/R7 `:99`**, the ordering caveat **`:97`**);
`docs/specs/p2-gnosis-server.md` (**§5.2** the route table · **§5.5** the transport-code table + the disjointness
clause · **§7.2** NEW-2 · **§9.5.1 `P-TP-3`** · **§9.5.4's `P-TP-6` note** · **§9.5.6's `(R4)` `RT(1)`–`RT(3)`**);
`docs/specs/p2-gnosis-server-live-pending-battery.md` (**§3.6** — the `R-L10` home and the `SIX ⇒ SEVEN` count);
`docs/specs/a2-override-routes-spec.md` (**§1** · **§9.2 (vii)/(viii)** · **§9.3** · **§13.1 `P-IM-38`/`P-IM-43`** ·
**§15**); `docs/specs/u4-cursor-paged-reads.md` (**§3.9** the `resync_required` rendering + **G4** · **§6.1**);
`docs/specs/durable-store-spec.md` (**§5.2 item 1** the closed-set amendment · **§5.4.A item 9** the four-home rule ·
**R-2 `:1625`** · **§6.4** the binary ledger); `docs/specs/engine-wire-contract.md` (**§7.1** the transport body ·
**§14.3**/**§14.4** the appendix precedents · the **§14.5** this unit owes — **LANDED 2026-09-22 (gate-5 fix, `RED-1`)**: the wire contract now carries `### 14.5` with the **6** clauses of §10, clause-name-first and verbatim, plus its two notes — the **accepted exposure `R-A`** (the redirect and the terminal-scrollback trigger forms; documented, never engineered around) and the clause/name/placement check); `docs/specs/authorship-provenance-spec.md`
and `docs/specs/f4-community-context-spec.md`/`6-f6-eval-spec.md` (the register-in-its-own-file convention);
`docs/research/astrographer-engine-shell-boundary.md:87` (the `C5` record that moves);
`docs/decisions.md`'s **`GNOSIS-RBAC-EDIT-ENFORCEMENT`** (**amended as to the transport/residual half only**, N-5), **`GNOSIS-ENGINE-TRANSPORT-AUTH`**
(the new row), **`PBT-GATE-MANDATORY`**, **`RESERVED-ERRVARIANTS-DISCIPLINE`**, **`ENGINE-COMMIT-TOKEN`**;
`docs/HANDOFF.md`'s RBAC rows (`:82`, `:91`) **and the consumer-adoption row `:99`**; `docs/defects.md`'s
`RBAC-DOC-DRIFT` precedent row and the CLOSED RBAC row;
`docs/specs/gnosis-async-authority-review.md` **`:151`** (the fourth stale live-census home, §6.3 cell 10);
`docs/next-steps.md`'s `AUTH` row; `docs/pending.md`'s RBAC/configuration rows.

---

## 16. What the remands changed, in one list (the pass's own record)

**§16 = round 1 (below); §16.1 = round 2.** **Round 1 landed 25 findings (7 MUST-FIX, 11 SHOULD-FIX, 7 NOTE) in one
pass, with no file outside this one touched.** The adjudications and their homes, so a later reader can check the pass
rather than re-derive it:

| finding | what moved | where |
| --- | --- | --- |
| **F-1** | the `.route()` census `14 ⇒ 18` | §1, §2.1, §2.2, §13.1 `P-IM-44`, §15 |
| **F-2** | the spawn radius `12 helpers / 12 sites` ⇒ **16 sites / 10 files** (11 helper-resident + 5 inline); the `a1` re-exec **excluded**; the `Stdio` characterisation corrected (`7` null + **9** sites pinning no `stdout`, i.e. inherited — not the pre-remand *"9 helpers"* reading) | §2.7, §6.2 row 12, §9.1, §14 item 10, §15 |
| **F-3** | the `getrandom 0.2.17` real API (`getrandom(dest) -> Result` — **no `fill`**), pinned; the `Err` arm added as the **third fail-closed trigger**; the `panic` alternative named and refused | §2.8, §7.1, §8.1, §13.1 `P-IM-47`, §14 item 3 |
| **F-4** | the seam re-shaped to **one wrapper** over an already-built `axum::Router`, its Rust spelling pinned; the bin as its **one production caller**; the ON/OFF matrices re-scoped to a **test-owned router**; `P-IM-44`'s bin half re-instrumented as the **source-text sweep**; `P-IM-48`'s items pinned by name | §0, §1, §4.4, §6.1, §6.2 row 1, §13.1 `P-IM-44`/`P-IM-48`, §14 item 2, §15 |
| **F-5** | the two typed-`DecodeError`-array rows re-derived: **no array edits**, the domain pinned **at 5**, a new leg added | §1, §6.2 rows 6/8/11, §6.2's derivation |
| **F-6** | the executed-count convention stated once (`1` case per sweep, sub-checks inside); `P-TP-10`'s terms re-priced `53 ⇒ 12`; **no cap moved** and the element-wise sum re-printed | §6.2 row 14, §13.1 note 2 + its table, §13.2, §13.4 item 5, §13.5 item 2, §15 |
| **F-7** | `P-IM-45`'s terms re-derived to agree with its own observable (`40` printed vs `30` counted ⇒ **`22` cases**) | §13.1 `P-IM-45` + note 2's table, §12 item 3 |
| **F-8** | §12 item 3's two figures: `5 ⇒ 7` count/corpus targets; `24 ⇒ 22` pairs | §12 item 3 |
| **F-9** | the `P-SM-12`/`P-IM-44` exempt-route overlap: the exempt leg **dropped from `P-IM-44`**, and note 1 made true | §13.1 `P-IM-44`/`P-SM-12`, §13.1 note 1 |
| **F-10** | the counting criterion restated as the **spelling** count with an enumerated instrument; the *"producer"* rule's `3` named as the wrong criterion; the response-side `DecodeError` variants' lack of wire spellings stated | §5.3 |
| **F-11** | the missing `p2` §5.5 cell added: the variant column and the *"total over the same domain … 5"* rule reconciled | §6.3 cell 1's sub-clause `1b` |
| **F-12** | `R-L10` (i): *"first stdout line"* ⇒ *"first **frame-matching** line, before the first successful status answer"*, with note 3 | §9.2 (i), §9.2 note 3 |
| **F-13** | the `P-TP-3`-extension divergence recorded as a dated residual | §6.3 cell 2, §14 item 13 |
| **F-14** | the `R-L9` re-run re-homed as a **live-runner** obligation + the battery's re-run marker | §9.2 note 4, §9.3 note 2, §11 row 6, §14 item 9 |
| **F-15** | the `docs/HANDOFF.md` **consumer-adoption cell** (*ADOPT `engine-wire-contract.md` §14.5*) | §6.3 cell 8's additive clause, §11 row 3 |
| **F-16** | the comparator's limbs narrowed to the three actual prohibitions; the invariant restated as the structural claim; the over-strong `return`/length bans dropped, the wrong-length handling kept | §4.3, §13.1 `P-IM-46` |
| **F-17** | the two-generations obligation settled as **probabilistic** (with its `2⁻²⁵⁶` and its blind spot), the injected-entropy seam refused | §7.5 (new), §13.1 `P-IM-47`, §15 |
| **F-18** | §4.5's length claim restated as *"no content-derived variable-length data"* | §4.5 |
| **N-1** | `server_status`'s printed arm list corrected to **22** (a third `404` restored) | §5.3, §15 |
| **N-2** | the exemption pinned as a **path** comparison + a variant table (`?query`, trailing slash, case, suffix, dot-segments, `//`) | §4.2 (d), §13.1 `P-SM-12`, §15 |
| **N-3** | the operator-terminal/scrollback exposure named as the same accepted class | §3.4, §14 item 1 |
| **N-4** | the `getrandom` claim narrowed to the **lock-level** claim; the build-level resolution left to the Implementer | §2.8, §14 item 8, §15 |
| **N-5** | the RBAC marker reads **amended as to the transport/residual half only** (the ruling re-affirmed) | §0, §6.3 cell 6, §11 row 1, §15 |
| **N-6** | the fourth stale live-census home added to the sweep | §6.3 cell 10 (new), §15 |
| **N-7** | §6.3 cell 1's two counts disambiguated (**family `6`** vs **tree `7`**; the clause quantifies over `7`) | §6.3 cell 1, §5.3 |

**Every figure this pass prints reproduces from its own terms (§15), and the three it could NOT reproduce are
carried as gaps, not omitted: the gate's `9`-helper criterion (§14 item 10), the pre-remand `12 helpers / 12 sites`
(a miscount, superseded by measurement), and the `6 §5.5-family × 22 = 132` pairing as a **case** count (superseded
by the stated convention, F-6).**

### 16.1 Round 2 — the CONFIRM pass's 7 findings (`AUTH-R2-1`…`AUTH-R2-7`), landed in ONE remand

**Round 2's verdict, recorded here so the loop's history is checkable from the contract:** **22 of round 1's 25
findings fully landed** (3 partial — `AUTH-R2-2`/`R2-3`/`R2-4`, fixed below), and the round **confirmed clean** the
seam's **buildability** (`axum` a **normal** `[dependencies]` entry with no `optional`/feature gate, so `axum::Router`
is nameable from the lib **and** a test target; the test-owned 20/21-row router derivable *(→ **21/22**, STALE-FIGURE MARKER 2026-09-27***); `P-SM-12`'s predicate run
over a **seeded** store's real `health()`), the corrected **censuses** (**18** `.route(` calls; **16/10** spawn sites
with the **`a1` re-exec excluded**; the `Stdio::null()` **7-in-3**; the **`6/7`** spellings; the **`132/154`** pairs),
the **arithmetic** (`P-TP-10` `12 ≤ 55`; `P-IM-45` `22 ≤ 40`; `Σ caps = 350 ≤ 400`), the battery's **`SIX ⇒ SEVEN`**,
**§6.3's 10 cells**, and the **register's shape** (`IM 5 · SM 1 · TP 1`, seven distinct `strat:` ids and tags, no
cross-row invariant — the `P-SM-12`/`P-IM-44` split now clean). **Findings: 1 MUST-FIX, 3 SHOULD-FIX, 3 NOTE.**

| finding | what moved (old → new) | where (this file) |
| --- | --- | --- |
| **`AUTH-R2-1`** (MUST-FIX — **adjudicated, implemented as ruled**) | the seam's **type contract** was internally contradictory: the one pinned spelling `pub fn wrap_with_transport_auth(app: axum::Router, token: AuthToken) -> axum::Router` had **no error channel**, while **three** cells required a fail-closed refusal at the seam — `P-IM-48`'s invariant (*"refuses at construction … never a wrapped router"*), its observable's *"1 unusable-token arm"* (counted against the cap), and §14 item 3's *"all three arms are deterministic"* — so a TestWriter deriving from this file alone would have had to **invent** the error type. **Landed:** the seam is **FALLIBLE with a named, lib-visible error type** — `-> Result<axum::Router, TransportAuthError>` + `pub enum TransportAuthError { UnusableToken }` (the **minimal** variant set: the generation `Err` and the hand-over `Err` belong to their own items) — added to **`P-IM-48`'s named-item list** and to **§6.1's new-module cell**; **§8.1's trigger 1 re-homed** from the removed *"auth ON constructor"* to that error arm (the seam **returns** rather than **wraps** on an unusable token); the **bin's step-14b call site** updated to the fallible `match` (**refuse before the bind**, one stderr line, no token material, with the `generation → wrap → hand-over → bind` order pinned in §8.3); **`P-IM-44`'s bin source-text limb** re-pinned to the fallible call **shape** (one call, whose `Ok` result is what `axum::serve` receives); the superseded bare-`Router` signature **kept as the dated record** and the **rejected alternative** (an infallible non-empty `AuthToken` constructor with trigger 1 re-homed to the constructor) **stated with its cost** — the **infallible-constructor reading is the rejected one** | §0, §1 item 7, §4.1 (a), §4.4 (signature + the error-type block + the rejected alternative + the bin's call shape), §6.1 rows 1–2, §8.1 trigger 1, §8.2's observable cell, §8.3, §13.1 `P-IM-44`/`P-IM-48` + note 2's table, §14 item 3, §15 (seam items, the error type, the call site) |
| **`AUTH-R2-2`** (SHOULD-FIX) | the **`src/`-cell census printed three ways** for one list (§1 item 8 *"4 `src/`/manifest cells + 1 non-change pin"*; §6.2 *"1 new module + 2 bin cells + 1 doc-comment set + 1 manifest line + 1 non-change pin"*; §15 *"5 + 1 pin"*). **Landed: one number, one unit, printed once and pointed at** — *"**`src/` = 6 cells (5 edits + 1 non-change pin)**"* — whose **home is §15**, with §6.2 carrying the pinned pointer that derives it element-wise from §6.1's four edit row-entries (one of which spans two file-cells) and §1 item 8 reading §15. **§12 item 1**, silent on `src/`, now names it as a pointer (it is in that item's scope: *"what the TestWriter derives"*) | §6.2 (the pinned pointer), §12 item 1, §1 item 8, §15 (the home) |
| **`AUTH-R2-3`** (SHOULD-FIX) | §0 read *"one new test-visible lib **constructor**"* (the F-4 marker re-worded but did **not** move the count) while the unit adds **five** seam items, and the wrapper is a **function over an already-built router**. **Also** `P-IM-48`'s observable said *"items pinned by name"* while its cell enumerated **4** against §15's **5**. **Landed:** §0 reads *"one new test-visible lib **seam** (**5** items, `P-IM-48`)"*; the `4 → 5` reconciliation is printed at `P-IM-48`'s item list, §6.1 row 1, and §15's seam-items row; the error type is stated as the **wrapper's signature half, not a sixth item** | §0 (the sentence + the R2 marker), §6.1 row 1, §13.1 `P-IM-48`, §15 |
| **`AUTH-R2-4`** (SHOULD-FIX) | §12 item 1 printed the superseded **`12`-spawn-site** scope while §2.7/§6.2 row 12/§14 item 10/§15 all read **16 sites / 10 files**. **Landed:** §12 item 1 now reads *"the **16** spawn **sites** over **10** test files (11 helper-resident + 5 inline, the `a1` re-exec excluded)"*; `12` now survives **only** inside §2.7's dated superseded block | §12 item 1 |
| **`AUTH-R2-5`** (NOTE) | the **OFF half** of the ON/OFF matrices is a **tautology over the test's own router** (the lib exposes only the wrapper; the bin always wraps), and §4.4 called it *"the off constructor"* — an item that does not exist. **Landed:** the one-clause disclosure — *the OFF limb asserts a property of the **test-owned router only**; the lib-level hermeticity claim is **`P-TP-6`'s unchanged `RT(1)` witness*** (measured: no configuration read is added, the witness needs no edit) — and **the "OFF constructor" noun is gone from §4.4**: the paragraph now says the default **is the default path**, with no OFF entry point. ***(AUTH REMAND ROUND 3, 2026-09-22 — AUTH-R3-8 corrects this cell's own wording: *"the word 'constructor' is dropped from §4.4"* was **inaccurate as written** — the word **survives** in §4.4 among the *"surviving uses"* (the round-2-time cell cited `:542`/`:552` for them; **the in-force line is `:571`** (measured at this pass's close — the round-5 finding's `:573` was taken two lines above it at its own read) — *"the lib exposes **no** 'OFF entry point'"*, the negation, which is the in-force half of the OFF-scope clause — **and the rejected-alternative paragraph `:680-692`** (the round-4-time `:554`/`:593-633` citations did **not** resolve against the file's post-remand bytes and are superseded; per this file's standing rule the **clause names** — *"the OFF-scope clause"*, *"the rejected-alternative paragraph"* — are the anchors, and the line numbers are this pass's reading, not a contract token), where the *"constructor"* occurrences are the **rejected infallible** reading and the distinction from the **fallible** item (2); **the phrase *"OFF constructor"* occurs NOWHERE in §4.4** — the pre-remand text it stood for survives only as the **negation** *"the lib exposes **no** 'OFF entry point'"*, and the quotation marks around it were the pre-remand claim's own — **AUTH-R4-9**), and again in the **rejected** infallible-constructor paragraph (`:680-692`). The accurate claim is the one landed here: the **OFF** noun was replaced with *"OFF entry point"*, and the surviving uses are **negations/rejections**, which is precisely what keeps §4.4's readings one-per-item after AUTH-R3-2 (the **fallible** constructor is the seam's item **(2)**, per §0's SEAM-ITEM NUMBERS pin, and is **not** the rejected infallible item). No contract change; the claim is now accurate.***)*** | §4.4 (the default-path clause, the new OFF-scope clause), §13.1 `P-IM-48`'s observable (the OFF matrix's scope), §15's config-read rows (unchanged) |
| **`AUTH-R2-6`** (NOTE) | `P-IM-44`'s terms (**`42`**) vs its own `20 × 2 = 40` matrix used **two units in one row**, while its siblings price their 2-limb matrices as **sub-checks** (`P-IM-45` = `10 + 10 + 2 = 22`; `P-TP-10` = one case per sweep). **Landed:** stated **once**, in the convention cell (§13.1 note 2), that `P-IM-44` is the one row pricing its `40` as **cases** because its terms print **both** factors — with the alternative (re-pricing to `20` cases) named and not taken, and **one reading, not two**. **The cap `50` covers either and did not move** | §13.1 note 2 (the AUTH-R2-6 clause) + note 2's table row |
| **`AUTH-R2-7`** (NOTE) | the **round-1 review report was not in the tree** at round 2's pass, so §16's `7/11/7` class split was unreproducible. **Landed:** a header/§16 pointer to the filed records, so the loop's history is discoverable from the contract. ***(AUTH REMAND ROUND 3, 2026-09-22 — AUTH-R3-6: the pointer's `…-auth-spec-gate-round2.md` spelling named a file that does **not** exist. The **single filed record** is `archive/reviews/2026-09-22-auth-spec-gate-rounds1-2.md` — **round 1's section and round 2's section in one file** — and the round-2 section of *this* file's own §16.1 is the second, in-tree half. Both the header's Gate-history bullet and this cell now name that one file; the pre-remand two-file spelling is superseded and kept as the dated record. The cell's gap paragraph below is corrected in the same pass: the record **is** filed now.***)*** | the header's **Gate history** bullet; §16/§16.1 |

**Figures this round re-checked and left alone (each reproduces):** the **18** `.route(` calls (§2.1/§2.2/§15); the
**16/10** spawn sites with the `a1` re-exec excluded (§2.7); the `Stdio::null()` **7**-in-**3** (§2.7); the **`6`/`7`**
spellings and the **`132`/`154`** pairs (§5.3/§15); the **seven** register rows with caps
`[50, 40, 45, 75, 45, 40, 55]`, `Σ = 350 ≤ 400`, max `75 ≤ 100` (§13.1/§13.2); the battery's **`SIX ⇒ SEVEN`** (§9.3);
**§6.3's ten `docs/` cells**; the seam's **item count at FIVE** (§6.1 row 1, `P-IM-48`, §15). ***(AUTH REMAND ROUND
3, 2026-09-22 — AUTH-R3-2: that last figure is **superseded**, not reprinted as in force: round 3's `AUTH-R3-2` added
the fallible, lib-visible constructor `try_from_declared_bytes` as the seam's **item (6)**, so the count reads **SIX**
in force; the `FIVE` above is kept as the round-2-time record. Every other figure this paragraph lists was re-derived
and left alone by round 3 (§16.2's figures table).***)***

**The two things this round could NOT verify, carried as gaps rather than omitted:** (1) **the round-1/round-2 record
files:** round 2's pass reported them absent from the working tree — `archive/reviews/` then listed the `a1`/`a2`
spec-gate rounds and the gate-1 record but **no `…-auth-spec-gate-round*.md`**. **AUTH-R3-6 corrects this round's own
spelling:** the record **is filed**, as the **single** file `archive/reviews/2026-09-22-auth-spec-gate-rounds1-2.md`
(round 1's section + round 2's section), which the header's Gate-history bullet now names — the superseded
`…-auth-spec-gate-round2.md` pointer named no file in the tree and is kept only as the dated record above. **This pass
verified the file's presence by path** and did **not** re-read its contents end-to-end, so *"the filed record's byte
content matches §16/§16.1"* remains **unverified here**; what this file asserts is **where** the record lives and that
its two sections are the round-1/round-2 pair. (2) **`P-IM-44`'s pricing could not be checked against a round-2
instruction beyond the one given** — the finding offers two remedies (state the convention once, or re-price to `20`
cases) and this pass took the **first**; the second would have moved a row's terms with no behavioural effect, and the
**cap `50` covers either** (§13.1 note 2).

**READ-REACH DISCLOSURE (round 3, AUTH-R3-10 — the same one-line disclosure the battery file's own long rows carry at
`p2-gnosis-server-live-pending-battery.md:234`).** This role's read tool returns about **2000 characters per line**, and
this file's §13.1 register rows, its §15 figurerows and the §16.1 finding rows are **single physical lines longer than
that**: each row's **head** (id, kind, invariant, and the first limbs of its observable) was read directly, while the
**tail** of the long cells was verified **by needle presence only** — targeted searches for the exact phrases this pass
edited or relied on (`wrap_with_transport_auth`, `1 unusable-token arm`, `an injected-failure path`, the `[RED — code
OWED]` marker, the cap cells, the `strat:` ids and tags). **No figure in this file was re-derived from a tail region
that was never read**; where a tail mattered to an adjudicated edit, the edit's own anchor text was read verbatim
before it was replaced. **A later reviewer comparing a row end-to-end must therefore re-read the row itself**, not this
disclosure, and the remedy for the long-row defect class remains the one the battery file already uses: cite by clause
name and re-read the row on the next pass.

### 16.2 Round 3 — the confirm pass's 10 findings (`AUTH-R3-1`…`AUTH-R3-10`), landed in ONE remand

**Round 3's verdict, recorded here for the same reason §16.1 records round 2's:** the round returned **10 findings —
3 MUST-FIX, 4 SHOULD-FIX, 3 NOTE** — and it **confirmed clean** the `18` `.route()` count with its needle warning
(§2.1/§2.2/§15), the **`16/10`** spawn census with the `a1` re-exec excluded (§2.7), the `getrandom` API and its
fallibility (§7.1), the **`6`/`7`** spellings and the **`132`/`154`** pairs (§5.3), `P-TP-10`'s `12 ≤ 55`,
`P-IM-45`'s `22 ≤ 40`, `Σ caps = 350 ≤ 400` (§13.1 note 2/§13.2), the battery's `SIX ⇒ SEVEN` (§9.3), the `p2` §5.5
cell (§6.3 cell 1/1b), the exemption (§4.2 (d)), the comparator's structural claim (§4.3), the R-A statement (§3.4),
the `P-TP-3` residual (§14 item 13), the `HANDOFF` clause (§6.3 cell 8) and the register's shape (§13.1). **Round 2's
7 findings were confirmed landed, two with residues — both fixed below (R3-2, R3-6).** The round-3 report itself is the
supervisor's filed record (the `archive/reviews/` precedent of §16.1's header bullet).

***(ITEM-NUMBER NOTE (AUTH-R4-4, read before the table below): the ordinals used **in this round's own record** — the
wrapper as **(5)** and the fallible constructor as **(6)** — are the round-2/round-3-time numbering and are **kept
verbatim here as the historical record**; in force the seam's items are **(1)** `AuthToken` · **(2)**
`try_from_declared_bytes` · **(3)** `generate_declared_secret` · **(4)** `write_secret_line` · **(5)** the comparator ·
**(6)** `wrap_with_transport_auth`, per §0's SEAM-ITEM NUMBERS pin, so a reader translating *"item (6)"* in this
section into the in-force reading must read **"the wrapper"** where this round said (5) and **"the constructor"**
where it said (6).)***

| finding | what moved (old → new) | where (this file) |
| --- | --- | --- |
| **`AUTH-R3-1`** (MUST-FIX — **adjudicated, implemented as ruled**) | the **`401` renderer's home was wrong**: three cells pinned a `[[bin]]`-private renderer (`§5.3` row 6: *"a **new** bin-private fn, §6 item 2"*; `§6.1` row 2(a): *"a new bin-private fn beside `resync_required_response`"*; `§6.2` row 1), while the **layer** is the **lib's** wrapper — the lib cannot call a `[[bin]]`-private fn, so the landing would have had either a **dead bin fn** (two `"unauthenticated"` literals ⇒ `P-TP-10`'s one-site invariant **fails**) or an **unassertable lib matrix**. **Landed:** the renderer lives in **`src/auth.rs`** (lib-visible, beside the layer); the **bin has no renderer for this code** and its `resync_required_response` stays the pre-existing, unrelated transport code; the bin's step-14b cell **loses its renderer** and the lib's file-cell **gains it** (the `src/` total stays **6**); `P-TP-10`'s *"produced by exactly one site"* now reads **one site, in the lib**; the superseded bin-renderer readings are kept as **dated records with the reason** | §5.3 (row 6 + the R3-1 marker), §6.1 rows 1–2, §6.2 row 1, §12 item 8, §14 item 2, §15 (`src/`-cell row), §13.1 `P-TP-10` |
| **`AUTH-R3-2`** (MUST-FIX — **adjudicated, implemented as ruled**) | **trigger 1's input was not constructible**: `AuthToken` is opaque, the generator is its only source, and §4.4 **rejected (priced)** the infallible non-empty-constructor reading — so no pinned item could hand the wrapper an unusable token, yet four cells (`P-IM-48`'s invariant, its observable's *"1 unusable-token arm"*, §8.2's observable, §14 item 3's *"all three arms are deterministic"*) required that arm. **Landed:** a **fallible, lib-visible constructor** — exact spelling `pub fn try_from_declared_bytes(bytes: &[u8]) -> Result<AuthToken, TransportAuthError>` — **added as the seam's item (6)**; it is **not** the rejected reading (that was the **infallible** constructor, which cannot express the unusable case at all — both now distinguished explicitly, the rejection kept as the dated record); the **generator calls it internally** (so the product of generation satisfies it and there is still **one** generation site) and a **`cargo test` target calls it directly**; **propagated:** §0's *"seam (5 items)"* ⇒ **6**, `P-IM-48`'s named-item list, §6.1 row 1, §15's seam row and its `src/`-cell derivation, and §8.1's trigger 1 now names the **constructible input path** (empty / not-`32` bytes) and its `Err` | §0, §1 item 7, §4.4 (the construction paragraph), §6.1 row 1, §6.2 (the six-cell derivation), §8.1 trigger 1 + its trigger-3 note, §8.2's observable cell, §13.1 `P-IM-48` (+ note 2's table, note 3), §14 item 3, §15 (seam-items row, `src/`-cell row) |
| **`AUTH-R3-3`** (MUST-FIX) | **the ordering invariant printed two orders**: §8.1 read `generation → hand-over → bind`, which **as evaluation order** is the very reading §8.3 **refuses**, while §8.3/§4.4/§6.1/`P-IM-44`/§15 pin the four-move `generation → wrap → hand-over → bind`. **Landed:** §8.1's sentence amended to the **four-move** order, and §4.4's bin-call-shape paragraph — the one other place the invariant was quoted in the old spelling — corrected with it; the superseded three-move spelling is kept (here and in §8.3's own dated note) as the dated record, so **one reading** holds everywhere | §8.1 (trigger 3's ordering sentence + the R3-3 marker), §4.4 (the bin-call-shape paragraph), §8.3 (its dated record, unchanged) |
| **`AUTH-R3-4`** (SHOULD-FIX) | (a) §6.1 row 2's step-14b block read as a **bin-side** `getrandom::getrandom` call while `P-IM-47` makes the **lib** generator the only source; (b) `P-IM-47`'s trigger-3 instrument was **hedged** (*"an injected-failure path at the seam, **if any**, or a source-text assertion"*). **Landed:** (a) the bin **calls the lib's generator** — one generation site, in `src/auth.rs`, no second `getrandom` site and no second token source; (b) the instrument is **PINNED as the source-text assertion** (the repo's own precedent, §4.3) and it is stated that **no failure-injection seam is added**, so the seam census stays exactly the **6** items of `P-IM-48` | §6.1 row 2 (b), §13.1 `P-IM-47`'s observable, §12 item 5, §14 item 3 |
| **`AUTH-R3-5`** (SHOULD-FIX) | §8.2's stderr cell enumerated **two** failure classes (*"a declared-secret failure vs a hand-over failure"*) while §8.1's trigger set is **three**. **Landed:** the cell now names **one of the THREE trigger classes** (generation failure — trigger 3; declared-secret failure — trigger 1; hand-over failure — trigger 2), matching the trigger set exactly | §8.2 (the stderr row) |
| **`AUTH-R3-6`** (SHOULD-FIX) | §16.1's `AUTH-R2-7` cell named a non-existent `…-auth-spec-gate-round2.md`, and its gap paragraph said the files were **absent** when the record **is** filed. **Landed:** both the header's Gate-history bullet and the cell name the **single** filed record `archive/reviews/2026-09-22-auth-spec-gate-rounds1-2.md` (**round 1's section `:7`** + **round 2's section `:41`**), with the two section anchors cited; the cell keeps the superseded pointer as its dated record, and the gap paragraph is corrected — **the file is present**, and what remains unverified is its **byte content**, not its existence | the header's **Gate history** bullet, §16.1 (`AUTH-R2-7` cell), §16.1's closing gap list |
| **`AUTH-R3-7`** (SHOULD-FIX) | §1 item 8's inline element list did **not** reproduce §15's five file-cells (`src/lib.rs` absent; one bin cell **double-counted** as *"2 bin cells"*), even though the total **6** agreed. **Landed:** §1 item 8 now reads §15's list **verbatim** — `1` new module + `1` lib re-export cell + `1` bin cell (the step-14b block) + `1` doc-comment set + `1` manifest line + `1` non-change pin — and §6.2's pinned pointer carries the **same six file-cells element-wise** (adjusting for R3-1's move of the renderer into the lib) | §1 item 8, §6.2 (the `src/` list + the new element-wise paragraph), §15 (`src/`-cell row) |
| **`AUTH-R3-8`** (NOTE) | §16.1's claim that *"the word 'constructor' is dropped from §4.4"* was **inaccurate**: the word survives at `:542`/`:552` **as negations** (correct reading). **Landed:** the cell's claim is made accurate — the **OFF** noun was replaced; the surviving uses are **negations/rejections** — and it is tied to AUTH-R3-2's distinction (the **fallible** constructor is item (6); the **infallible** one stays rejected). **No contract change** | §16.1 (`AUTH-R2-5` cell) |
| **`AUTH-R3-9`** (NOTE) | the `Stdio` census is **stdout-only** and `tests/blind_u4_cursor_paged_reads_greens.rs:79` **also** nulls the child's **stderr**, so §9.2 (vi)'s stderr negative cannot be observed from that helper. **Landed:** §9.2 (vi) states that **the stderr-piped requirement rides `R-L10`'s driver** (the out-of-tree runner that owns the spawn), that a helper wanting the (vi) negative must **un-null `stderr`**, and that the census's stdout-only scope is the reason the census cannot settle it — plus note 5, which also fixes (vi)'s lib half's reach | §9.2 (vi), §9.2 note 5 (new) |
| **`AUTH-R3-10`** (NOTE) | the register/§15/§16.1 rows exceed this role's per-line read cap (~2000 characters), so a later reviewer must know which tails were verified by needle presence only. **Landed:** a one-line **read-reach disclosure** in the same form as the battery file's own precedent (`p2-gnosis-server-live-pending-battery.md:234`), stating the cap, what was read directly (row heads) and what was verified by needle presence (§16.1's closing block) | §16.1 (the read-reach disclosure) |

**The one-home / one-reading table this remand leaves behind, so a TestWriter never has to reconcile two spellings:**

| criterion | its ONE reading | its ONE home |
| --- | --- | --- |
| the `401`'s **home** | the **lib** (`src/auth.rs`), beside the wrapper; the bin has **no** renderer for this code (its `resync_required_response` is unrelated) | §5.3 row 6 (+ the R3-1 marker); §6.1 rows 1–2; §6.2 row 1; §12 item 8; §14 item 2; §15 |
| the `401`'s **bytes** | `401` + `Content-Type: application/json` **exactly** + `{"code":"unauthenticated","message":"<detail>"}` (key order `code`, `message`), **no** `WWW-Authenticate`, **no** envelope, byte-identical across all **eleven** failures (§4.6's ten forms **plus** the repeated-header form), message wording unpinned | §5.1/§5.2; §4.6; §13.1 `P-IM-45` |
| **trigger 1's input, home and guard** | the byte slice that is **empty / not `32`** bytes, turned into a token only by the **fallible, lib-visible** constructor `try_from_declared_bytes` (`Err(UnusableToken)`) — **and that `Err` IS trigger 1's home and the asserted arm** (AUTH-R4-1); the **wrapper's** `Err` return is a **DEFENSIVE GUARD — retained, unreachable by construction on every landed path** (the bin's `Err => exit(1)` arm included), asserted only as a call **shape** by source text, never as a reachable arm | §4.4 (the construction paragraph + the item list); §8.1 trigger 1; §8.2; §13.1 `P-IM-48`; §14 item 3; §15 (seam items) |
| **the three triggers' instruments** | trigger 1 — the **constructor's** `Err` (lib, deterministic, drivable: `try_from_declared_bytes` on an empty / not-`32` slice); trigger 2 — `write_secret_line` handed a **failing writer** (lib); trigger 3 — a **source-text assertion** over `generate_declared_secret` (no failure-injection seam anywhere) | §8.1; §8.2's observable; §13.1 `P-IM-47` (trigger 3's instrument clause) / `P-IM-48`; §12 item 5; §14 item 3 |
| **the ordering** | **D-43 (2026-12-14), in force:** `generate → construct/validate → hand-over (write + flush) → provider probe/measurement → store open → boot wiring + D-41 comparison → wrap → bind` — the hand-over is emitted **first** because the spawn-channel handshake is liveness-critical; a post-hand-over **store-open refusal** still prints one stderr line and exits non-zero, and the consumer discards the token; the auth-stage refusals still emit no token line, and an unreachable/unusable provider still settles `Degraded` and serves. (§8.3's D-43 marker is the authority.) **Pre-D-43 record:** `generate → construct/validate → wrap → hand-over → bind` (**five** moves, AUTH-R4-1: **no token line before the wrap succeeds, and the refusal — the constructor's `Err` — precedes the hand-over and the bind**); the round-3-time four-move spelling is the dated record | §8.3 (the D-43 order clause + its pre-D-43 record); §8.2's `stdout` cell (the D-43 note); §8.1 (trigger 1 + trigger 3's ordering sentence + the R4-1/D-43 markers); §4.4's bin-call-shape paragraph (the D-43 marker); §6.1 row 2; §13.1 `P-IM-44` limbs (c)/(d); §15 (the ordering row) |
| **the ordering's instrument** | the **bin's own source text**: `P-IM-44`'s sweep asserts the **D-43 textual order** `generate_declared_secret` → `try_from_declared_bytes` (**first**) → `write_secret_line` → `try_from_declared_bytes` (**second**) → `wrap_with_transport_auth` → `TcpListener::bind`, with the bind last (**needle-position** assertions, 1 case) — AUTH-R4-3, re-pinned by D-43. **Pre-D-43 record:** `generate_declared_secret` → `try_from_declared_bytes` → `wrap_with_transport_auth` → `write_secret_line` → `TcpListener::bind`, with no token-line write before the wrap. The live witness is `tests/d43_handshake_order.rs` (a slow provider stub and a store-refusal spawn) | §13.1 `P-IM-44`'s observable (limb (d)); §6.2 row 12; §8.3; §15 |
| **the seam's items and their spelling** | **six**, in ONE numbering (AUTH-R4-4): **(1)** `AuthToken` · **(2)** `try_from_declared_bytes` · **(3)** `generate_declared_secret` · **(4)** `write_secret_line` · **(5)** the comparator (module-private by design) · **(6)** `wrap_with_transport_auth`; items (1)–(4) and (6) are **lib-visible and re-exported**, and the error type `TransportAuthError { UnusableToken, CspRngUnavailable }` is the **signature half of (2), (3) and (6)** — not a seventh item | §0's SEAM-ITEM NUMBERS marker; §4.4 (the item list + the visibility rule + its rejected reading); §6.1 row 1; §13.1 `P-IM-48`; §15 |
| **the generation site** | **one**, in the **lib** (`src/auth.rs`, the `getrandom 0.2.17` call inside item (3) `pub fn generate_declared_secret() -> Result<[u8; 32], TransportAuthError>`, **lib-visible**); the **bin calls the lib's generator** and never `getrandom` itself; the generator calls item (2) `try_from_declared_bytes` internally | §7.1; §6.1 row 2; §13.1 `P-IM-47`; §15 |
| **the comparator** | the **structural** claim (no early exit, no prefix acceptance, no branch on the match count) + wrong-length handling, carried by a **source-text probe** over the one comparator fn — **no** timing test | §4.3; §13.1 `P-IM-46`; §12 item 5 |
| **the frame / encoding / lifecycle** | `gnosis-server: transport token: ` + **64** lower-case hex characters + **one** `\n`, on **stdout**, once per boot, before the bind; process-memory-only; never logged/echoed/persisted; two generations differ **probabilistically** (`2⁻²⁵⁶`, §7.5) | §7.2/§7.3/§7.4/§7.5; §13.1 `P-IM-47` |
| **the matrix scope** | the **lib**-level ON/OFF matrices run over a **test-owned** router (`route_bijection()`'s 21 rows *— **`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27: **22** in force*** + stubs + the real `health()`) wrapped by the **one** wrapper; the *"the bin's router is wrapped, outermost, once"* half is a **bin source-text sweep**; the **spawn** half is `R-L10` | §4.4 (the test-owned-router clause); §13.1 `P-IM-44`; §9.2; §14 item 2 |
| **the register observables** | one row per id, 7 rows, `IM 5 · SM 1 · TP 1`, caps `[50, 40, 45, 75, 45, 40, 55]`, `Σ = 350 ≤ 400`, `max 75 ≤ 100`, distinct `strat:` ids and tags, no row asserting another row's invariant, sweeps = **1 case** with sub-checks — and the seam's item count is **6** wherever it is read. **The terms, re-derived after round 4 (AUTH-R4-3/5/7): `43, 23, 8, 74, 43, 24, 12`, `Σ terms = 227 ≤ Σ caps = 350`, every term `≤` its own cap** — and the **five-move order** is instrumented by `P-IM-44`'s limb (d), **and in force the terms read `49, 35, 8, 12, 44, 26, 13` with `Σ terms = 187 ≤ Σ caps = 350` (AUTH GREEN-STAGE RECONCILE, 2026-09-22 — §16.6: the corpora widened, and `A-17`'s `11` for `P-IM-47` (`74 ⇒ 11`) is superseded by `12`; the `227` and `164` lists above are the round-4-time and `A-17`-time records)** | §13.1 (+ notes 1–3), §13.2, §13.5; §15 |

**Figures this round re-derived, each with its instrument (and every one unchanged by the ten findings):**

| figure | value | instrument |
| --- | --- | --- |
| the live `router()` `.route()` calls | **18** | a line-level sweep of `src/bin/gnosis_server.rs:950-981` for `.route(`; the ordered call sites reproduce `3 + 2 + 4 + 1 + 1 + 3 + 4 = 18` (§2.1) |
| the `(verb, path)` rows | **21** *(**`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — **`22`** in force: `11 + 3 + 3 + 4 + 1`)* | `route_bijection()` (`src/server.rs:86-118` *→ **`:86-126`***), `11 + 3 + 3 + 4`; the needle warning stands: a needle pinned at `14` passes on the pre-`A2` tree (§2.2) |
| the spawn sites / files | **16 / 10** (`11` helper-resident + `5` inline; **DOC-REVIEW gate, gate 7+8 CONSOLIDATED, 2026-09-27: the in-force reading is `17 / 11` — `12` helper-resident + `5` inline — the blind set's own driver added; §2.7's dated marker is the correction's home, and this cell is the round-4-time record**) | a sweep of `tests/` for `Command::new`, then per-match target classification; the `a1` re-exec excluded by target (`current_exe()`, §2.7) |
| the `Stdio` configurations | **7** `null` + **9** unset (stdout only — AUTH-R3-9) | the same sweep, reading each site's `.stdout` pin (§2.7) |
| the transport spellings | **`5 ⇒ 6`** family, **`6 ⇒ 7`** tree-wide | the spelling enumeration, each entry a string literal with a named home (§5.3) |
| the disjointness pairs | **`6 × 22 = 132`** (family) and **`7 × 22 = 154`** (tree-wide), the new code's own **`1 × 22 = 22`** | the two sweeps, **one case each**, pairs as sub-checks (§13.1 note 2, `P-TP-10`) |
| the register | **7 rows**, caps `[50, 40, 45, 75, 45, 40, 55]`, **`Σ = 350 ≤ 400`**, max **75**, kinds `IM 5 · SM 1 · TP 1` | the cap cells, read element-wise (§13.2); terms `49, 35, 8, 12, 44, 26, 13` (§16.6's corpora-widening reconcile — see the pointer below), and the round-1-time `42, 22, 8, 73, 43, 24, 12` / round-4-time `43, 23, 8, 74, 43, 24, 12` (`Σ = 227`) / `A-17`-time `11` lists are the dated records |
| the `src/` cells | **6** (5 edits + 1 pin) — unchanged by R3-1 (the renderer moved **between** two cells) and by R3-2 (the constructor is an item **inside** `src/auth.rs`) | §15's `src/`-cell row (the one home), §6.2's element-wise list, §1 item 8 |
| the battery's row count | **`SIX ⇒ SEVEN`** (`1 + 6 = 7`) | §3.6's own two tables (§9.3) |
| the seam's items | **6** | §13.1 `P-IM-48` (the named list), §6.1 row 1, §15 — three printings, **one** list |

**What this round could NOT reproduce, carried as gaps rather than omitted:** (1) **the round-3 report's own text** — it
is the supervisor's filed record, not in this file, so the ten findings' *wording* is summarized here rather than
quoted; the three adjudications are implemented **as ruled** and their old→new text is in the table above. (2) **The
tails of the long register/§15 rows** were verified by **needle presence**, not read end-to-end — disclosed in full in
§16.1's read-reach disclosure (AUTH-R3-10). (3) **The archived `rounds1-2` file's content** was not re-read this pass;
its **presence and its two section anchors** (`:7` round 1, `:41` round 2) were verified by path and heading only
(AUTH-R3-6). (4) **No tree-side measurement was re-run by this role** — it holds no shell, so every `file:line`,
census and pair figure above is the number the round-3 pass **verified clean**, re-derived here from **its own terms**
in this file's text (which is what §15's table exists for), not re-measured.

**The one-home / one-reading check for AUTH-R3-1 and AUTH-R3-2, in one place:** the **renderer** has one home (§5.3's
row 6 + the lib's file-cell in §6.1 row 1), one spelling of its bytes (§5.1), and one count (`P-TP-10`'s one-site sweep
over `src/`, in the lib); the **constructor** has one home (§4.4's construction paragraph + `P-IM-48`'s item **(2)**,
per §0's SEAM-ITEM NUMBERS pin — the round-3-time *"item (6)"* spelling is corrected by AUTH-R4-4), one
exact Rust spelling (`try_from_declared_bytes`), one error variant (the same `UnusableToken` the wrapper returns), one
internal caller (**item (3)** `generate_declared_secret` — keeping the single generation site) and one external caller class (a `cargo test`
target); and the **infallible** constructor remains **rejected**, distinguishable from both by its own name in every
cell where it appears. **No criterion is now asserted in two places, and no order, count or instrument is printed two
ways.**

### 16.3 Round 4 — the seam pass's 9 findings (`AUTH-R4-1`…`AUTH-R4-9`), landed in ONE remand

**Round 4's verdict, recorded here for the same reason §16.1/§16.2 record theirs:** the round returned **9 findings —
2 MUST-FIX, 4 SHOULD-FIX, 3 NOTE** — and it **verified all ten of round 3's findings landed** and every spot-check
clean; the loop was blocked **only on the seam**. The two MUST-FIX were **adjudicated** (option A on `AUTH-R4-1`: keep
the wrapper's signature, re-home trigger 1) and are implemented **as ruled**; the four SHOULD-FIX and three NOTE are
implemented with the remedy **chosen once** and stated in the cell. **The round-4 report itself is the supervisor's
filed record** (the `archive/reviews/` precedent of §16.1's header bullet).

***(ITEM-NUMBER NOTE (AUTH-R5-8 — the §16.2-style translation note this section lacked): the two ordinals the
`AUTH-R4-2` cell below prints as *"(2) generator"* and *"(3) hand-over helper"* are the **pre-pin, pre-AUTH-R4-4
numbering** (the seam's items were renumbered when §0's SEAM-ITEM NUMBERS pin landed: in force the generator is **(3)**
`generate_declared_secret` and the hand-over helper **(4)** `write_secret_line`). The cell is **kept verbatim as this
round's own record**, so a reader translating it must read **"(3) generator"** where the cell says (2) and **"(4)
hand-over helper"** where it says (3); **no in-force cell uses those two pre-pin ordinals** (§6.1 row 1, §13.1
`P-IM-47`/`P-IM-48`, §15 and §16.2's table all print the canonical set). **In force the seam's items are** **(1)**
`AuthToken` · **(2)** `try_from_declared_bytes` · **(3)** `generate_declared_secret` · **(4)** `write_secret_line` ·
**(5)** the comparator · **(6)** `wrap_with_transport_auth`, per §0's pin.)***

| finding | what moved (old → new) | where (this file) |
| --- | --- | --- |
| **`AUTH-R4-1`** (MUST-FIX — **adjudicated, implemented as ruled; option A**) | **trigger 1's home was unreachable**: §8.1, §14 item 3 and §13.1 note 2 named the **wrapper's** `Err` as trigger 1's home, but that arm **can never be entered** (no unusable `AuthToken` can exist: the type is opaque, the generator only yields `Ok`, and the constructor **returns** `Err` instead of an unusable token), while §8.2 and §16.2 named the **constructor's** `Err` — **one criterion, two homes, and the printed home unassertable**. **Landed:** §8.1/§14 item 3/§13.1 note 2 now name the **constructor's** `Err` (`try_from_declared_bytes` on an empty / not-`32` slice) as **the refusal's home and the asserted arm**, and label the **wrapper's** `Err` a **DEFENSIVE GUARD — retained, unreachable by construction on every landed path**, explicitly including the bin's `Err => exit(1)` arm (*"it exists so the type system forbids passing an unusable token, and no red-set case may assert it as a reachable arm"*); **the ordering is restated as FIVE moves** — `generate → construct/validate → wrap → hand-over → bind` — with the invariant **no token line is written before the wrap succeeds; the refusal (the constructor's `Err`) precedes the hand-over and the bind**, and the superseded three- and four-move spellings kept as dated records | §1 item 4, §4.4 (the error-type block + the bin's call shape + the item list), §8.1 trigger 1 + trigger 3's ordering sentence, §8.2's observable cell, §8.3, §13.1 `P-IM-44`/`P-IM-48` + note 2's table, §14 item 3, §15, §16.2's one-home table |
| **`AUTH-R4-2`** (MUST-FIX — **adjudicated, implemented as ruled**) | the seam's items **(2) generator** and **(3) hand-over helper** were **unpinned**: `P-IM-48` claimed *"pinned by name and Rust spelling"* while a `pub fn` sweep found only the wrapper, the constructor and `getrandom`; the generator's visibility was printed as *"module-private or `pub`"* (a **two-reading licence**) though **three** cells require it **lib-visible and callable** (§6.1 row 2(b) — the bin calls it; §7.5 — a test draws two tokens through it; `P-IM-47`'s terms — a capture-buffer round trip and a failing-writer arm), and the helper's **writer parameter and error channel were unnamed**. **Landed:** both pinned by **exact `pub fn` spelling, byte type, error type and visibility** — `pub fn generate_declared_secret() -> Result<[u8; 32], TransportAuthError>` (the **32 bytes as a type-level `[u8; 32]`**, so §7.1's shape is the return type; `Err` = `CspRngUnavailable`, trigger 3) and `pub fn write_secret_line<W: std::io::Write>(writer: &mut W, token: &AuthToken) -> Result<(), std::io::Error>` (the **writer type and the error channel named**, the writer's own error propagated, trigger 2) — printed in **§4.4's item list**, `P-IM-47`/`P-IM-48`'s named lists, §6.1 row 1, §7.1/§7.2 and §15; **the *"module-private or `pub`"* licence is DROPPED and the module-private form named as the REJECTED reading with its cost (the three cells that require the call)**; and `P-IM-48`'s claim is **narrowed so it is true of all six items** — item **(5)**, the comparator, is private **by design**, **exempted explicitly**, with *"it is the only spelling of the comparison in `src/`"* (asserted by `P-IM-46`'s structural probe) named as what is asserted about it | §0, §1 item 7, §4.4 (the new item block + the visibility rule + the rejected reading), §6.1 row 1, §7.1, §7.2, §13.1 `P-IM-47`/`P-IM-48` + note 2's table, §15 |
| **`AUTH-R4-3`** (SHOULD-FIX) | the five-move ordering had **no instrument**, and two of §16.2's six claimed homes did not carry it (`P-IM-44`'s row and §15's census). **Landed:** the instrument is **named** — `P-IM-44`'s bin source-text sweep **gains the textual-order limb**: the needle positions of `generate_declared_secret`, `try_from_declared_bytes`, `wrap_with_transport_auth`, `write_secret_line` and `TcpListener::bind`, with the bind last and no token-line write before the wrap (the repo's own source-text precedent), priced as **+1 term** in `P-IM-44`'s row (**`42 ⇒ 43 ≤ 50`**) — **and §15 gains the ordering row** (value + instrument); §16.2's home list corrected to `P-IM-44` limbs (c)/(d) ***(AUTH-R5-2: the `42` in this parenthetical is this round's own old→new record and is the last place the row's pre-R4-3 term count is printed; the row's terms read **`43`** in force (§13.1 note 2's table, §13.2, §16.3's figures table).)*** | §8.3 (the instrument sentence), §6.2 row 12, §13.1 `P-IM-44`'s invariant + observable + note 2's table, §15 (the new ordering row), §16.2's one-home table |
| **`AUTH-R4-4`** (SHOULD-FIX) | the seam's **ordinal labels collided**: §13.1 numbered the wrapper **(5)** and the constructor **(6)**, §15 numbered the constructor **(2)** and the wrapper **(6)**, and §6.1 credited the error type to *"items 5/6"* — so *"item (6)"* denoted **different items in different cells**. **Landed:** **ONE numbering**, pinned once at §0's **SEAM-ITEM NUMBERS** marker and printed identically at §6.1 row 1, §13.1 `P-IM-48` and §15 — **(1)** `AuthToken` · **(2)** `try_from_declared_bytes` · **(3)** `generate_declared_secret` · **(4)** `write_secret_line` · **(5)** the comparator · **(6)** `wrap_with_transport_auth` — and **§6.1's error-type clause names the constructor and the wrapper in words** rather than by ordinal (the round-2-time numbering is kept only as §0's dated record) | §0 (the new pin), §6.1 row 1, §13.1 `P-IM-48`, §14 item 3, §15, §16.2 |
| **`AUTH-R4-5`** (SHOULD-FIX) | `P-TP-10`'s **enumeration had six terms (= `11`)** while its cell, §13.2's chain (`1 + 1 + 2 + 5 + 1 + 1 + 1 = 12`) and §16.2 printed **`12`**; the unaccounted limb was *"`StoreError::from_wire` still resolves a known §11 code"*. **Landed: one reading** — that limb is **named in the invariant** (with its provenance and the note that the row's terms therefore read `12`, this clause the **seventh** of them) and **counted as the seventh term** in note 2's table (`1` known-code resolution), so **the enumeration and the printed total now agree at `12`**; §13.1 note 2's F-6 marker now says the chain was arithmetically right and the **enumeration** one limb short. **No cap moves (`12 ≤ 55`)** | §13.1 `P-TP-10`'s invariant, note 2 + its table, §15, §16.2 (unchanged at `12`) |
| **`AUTH-R4-6`** (SHOULD-FIX) | the *"alternatives priced and refused, this unit's own | 13"* cell **did not reproduce**: §7.1's **std-only-source** refusal was not among the 13 (⇒ `14` under the cell's own scope), §7.5's second printed refusal was unpriced, and the step chain landed on **11**, not 13. **Landed — the remedy chosen ONCE, and it is the SCOPE form:** the cell is **SCOPED to *"the refusals THIS list names"***, §7.1's **std-only source** is **added to the list** (⇒ **`14`** then; **round 5's AUTH-R5-3 re-derives the same list ONE group per §-home and reads `15`** — the enumeration names fifteen entries while round 4's chain printed fourteen, because its `+ 2` double-counted two entries already inside its `12` and left §5.3 (i), §5.3 (iii) and §8.3 in no group), and the chain is **re-derived and reproduces** (**round 5's chain: `2 + 1 + 2 + 1 + 2 + 4 + 1 + 1 + 1 = 15`**, against round 4's superseded `2 + 1 + 1 + 1 + 1 + 3 + 1 + 1 + 1 = 12`, `+ 2 = 14`), with §4.4's **module-private** reading added as a named entry (it is one of the refusals this unit now prices); the refused readings the cell **deliberately does not price** (§7.5's spawned-boots instrument, §4.4's removed bare-`Router` signature) are **named** so the scope cannot be over-read | §15 (the alternatives row) |
| **`AUTH-R4-7`** (NOTE) | §4.6 pins *"multiple (repeated) `Authorization` values ⇒ the unauthenticated outcome"* but `P-IM-45`'s corpus/terms were exactly the **ten** other forms. **Landed:** the form **joins the corpus as the eleventh** (`P-IM-45`'s invariant + its probe count `10 ⇒ 11`, terms `11 + 10 + 2 = 23 ≤ 40`, with the wording of the pair-equalities following to ELEVEN), §4.6's own sentence cited as its home, and §15's presentation-failures row moved **`10 ⇒ 11`** | §4.6 (unchanged — it is the home), §13.1 `P-IM-45` (invariant + observable), note 2's table, §6.2 row 1, §15 |
| **`AUTH-R4-8`** (NOTE) | the `Command::new` sweep finds **18** matches, while the census accounted for 16 bin-target sites + the 1 named `a1` re-exec exclusion = **17**. **Landed:** the **18th** is named — `tests/eval_harness.rs:802`, target **`CARGO_BIN_EXE_gnosis-eval`** — with the same treatment the `a1` site got: it spawns a **different binary** (`gnosis-eval`, not `gnosis-server`), opens no port, receives **no hand-over line**, carries **no token obligation**, and **must not be edited** by the spawn pass; and the arithmetic is printed (`16 + 1 + 1 = 18` ✔) | §2.7 (the new exclusion paragraph), §15's spawn-sites row |
| **`AUTH-R4-9`** (NOTE) | §16.1's `AUTH-R2-5` cell cited *"`:542`/`:552`"* for the surviving uses of the word "constructor", and the phrase *"OFF constructor"* occurs **nowhere**. **Landed (round 4):** the citation is **corrected** to the in-force lines — *"`:554`"* then, which is **`:571`** at this pass's close (the negation *"the lib exposes **no** 'OFF entry point'"*; the round-5 finding read it at `:573`, two lines below, **AUTH-R5-9**) — and the **rejected-alternative paragraph**, cited then as `:593-633` and **now `:680-692`** — with the *"OFF constructor"* spelling **labelled as the pre-remand claim's own quotation**, in force **nowhere** in §4.4; the cell's claim otherwise stands (the **OFF** noun was replaced; the surviving uses are negations/rejections). **Round 5's re-check (AUTH-R5-9):** neither the round-4 pair (`:554`/`:593-633`) nor the round-5 finding's `:682-695` resolves to the paragraph's own opening line — the rejected-alternative paragraph **opens at `:680`** and ends at `:692` (the reviewer's `:682-695` overlapped its interior, and neither `:554` nor `:573` is the negation's own line at this pass's close), so the **clause names are the anchor** here too; the line numbers are printed as this pass's reading, not as a contract token | §16.1 (`AUTH-R2-5` cell) |

**The one-home / one-reading table this remand leaves behind — covering every criterion the round-4 pass listed, so a
TestWriter never has to reconcile two spellings:**

| criterion | its ONE reading | its ONE home |
| --- | --- | --- |
| **the `401`'s home** | the **lib** (`src/auth.rs`), beside the wrapper; the bin has **no** renderer for this code | §5.3 row 6; §6.1 rows 1–2; §6.2 row 1; §12 item 8; §14 item 2; §15 |
| **the `401`'s bytes** | `401` + `Content-Type: application/json` **exactly** + `{"code":"unauthenticated","message":"<detail>"}` (key order `code`, `message`), **no** `WWW-Authenticate`, **no** envelope, byte-identical across **all ELEVEN** failures (§4.6's ten forms **plus** the repeated-header form), message wording unpinned | §5.1/§5.2; §4.6; §13.1 `P-IM-45`; §15 |
| **trigger 1's home, and the guard** | the **constructor's** `Err` — `try_from_declared_bytes` on an **empty / not-`32`** slice — is **the refusal's home and the asserted arm**; the **wrapper's** `Err` is a **DEFENSIVE GUARD, retained and unreachable by construction**, asserted only as a call **shape** by source text (the bin's `Err => exit(1)` arm is the same guard) — **no red-set case asserts it as reachable** | §1 item 4; §4.4 (the construction paragraph + the bin's call shape); §8.1 trigger 1; §8.2; §13.1 `P-IM-48`; §14 item 3; §15 |
| **the three triggers' instruments** | trigger 1 — the constructor's `Err` (lib, deterministic, drivable); trigger 2 — `write_secret_line` handed a **failing writer** (lib); trigger 3 — a **source-text assertion** over `generate_declared_secret` (no failure-injection seam anywhere) | §8.1; §8.2's observable; §13.1 `P-IM-47`/`P-IM-48`; §12 item 5; §14 item 3 |
| **the ordering, and its sweep** | `generate → construct/validate → wrap → hand-over → bind` (**five** moves; no token line before the wrap succeeds; the refusal precedes the hand-over and the bind) — with its **instrument** `P-IM-44`'s **source-text needle-position sweep over the bin** (limbs (c)/(d)) | §8.3; §8.1 (triggers 1/3's ordering sentences); §4.4's bin-call-shape paragraph; §6.1 row 2; §13.1 `P-IM-44`; §15 |
| **the generation site** | **one**, in the **lib** — item (3) `generate_declared_secret` (`getrandom 0.2.17`); the bin **calls it**, never `getrandom`; it calls item (2) internally | §7.1; §6.1 row 2; §13.1 `P-IM-47`; §15 |
| **the comparator** | item **(5)**, **module-private by design**, **exempted explicitly** from the seam's visibility rule; asserted by the **structural source-text probe** (no early exit, no prefix acceptance, no branch on the match count) + wrong-length handling — **no** timing test | §4.3; §13.1 `P-IM-46`; §12 item 5; §15 |
| **the frame / encoding / lifecycle** | `gnosis-server: transport token: ` + **64** lower-case hex characters + **one** `\n`, on **stdout**, once per boot, before the bind; process-memory-only; never logged/echoed/persisted; two generations differ **probabilistically** (`2⁻²⁵⁶`, §7.5); the writer and its error channel are item (4)'s named ones | §7.2/§7.3/§7.4/§7.5; §13.1 `P-IM-47`; §15 |
| **the matrix scope** | the **lib**-level ON/OFF matrices run over a **test-owned** router wrapped by the **one** wrapper; *"the bin's router is wrapped, outermost, once"* is the **bin source-text sweep**; the **spawn** half is `R-L10` | §4.4; §13.1 `P-IM-44`; §9.2; §14 item 2 |
| **the seam's six items, spelled** | **(1)** `AuthToken` · **(2)** `pub fn try_from_declared_bytes(bytes: &[u8]) -> Result<AuthToken, TransportAuthError>` · **(3)** `pub fn generate_declared_secret() -> Result<[u8; 32], TransportAuthError>` · **(4)** `pub fn write_secret_line<W: std::io::Write>(writer: &mut W, token: &AuthToken) -> Result<(), std::io::Error>` · **(5)** the comparator (**private by design**) · **(6)** `pub fn wrap_with_transport_auth(app: axum::Router, token: AuthToken) -> Result<axum::Router, TransportAuthError>` — items (1)–(4), (6) **lib-visible and re-exported**, the error type `TransportAuthError { UnusableToken, CspRngUnavailable }` the **signature half of (2)/(3)/(6)**, and the **bin's call site** (§4.4's step-14b block, `:1223`–`:1225`) the **one** production caller | §0 (SEAM-ITEM NUMBERS); §4.4; §6.1 row 1; §7.1/§7.2; §13.1 `P-IM-48`; §15 |
| **the register observables** | 7 rows, `IM 5 · SM 1 · TP 1`, caps `[50, 40, 45, 75, 45, 40, 55]`, `Σ caps = 350 ≤ 400`, max `75 ≤ 100`, distinct `strat:` ids and tags (the seven **tags** are `AUTHIM44`…`AUTHIM48`, `AUTHSM12`, `AUTHPTP10` — §13.3's list; each row's `strat:` id is read in **its own column cell** and is **not** re-printed here, so this table is not a second home for them), **terms `43, 23, 8, 74, 43, 24, 12` (`Σ terms = 227 ≤ 350`)**, sweeps = **1 case** with sub-checks, no row asserting another row's invariant — **and in force (AUTH GREEN-STAGE FIX, 2026-09-22 — `A-17`) the terms read `43, 23, 8, 11, 43, 24, 12` (`Σ terms = 164 ≤ 350`), `P-IM-47` alone re-priced `74 ⇒ 11` and no cap moved** | §13.1 (+ notes 1–3), §13.2, §13.3, §13.5; §15 |

**Figures this round re-derived, each with its instrument (only the round-4 findings' four move).** ***(AUTH-R5-2/R5-7/R5-3 re-read three rows of this table against the round-4-time text it inherited and print the in-force value beside it: `P-IM-44`'s terms read **`43`** — the `42` was the pre-R4-3 value; `P-IM-45`'s pair legs are the **`C(11,2) = 55`** family over the eleven probes, not the `10 × 2 = 20` the row printed; the priced-and-refused alternatives read **`15`**. **No term, cap or figure moved by these three corrections** — `Σ terms` stays `227` and `Σ caps` stays `350`.)*** ***(AUTH GREEN-STAGE FIX, 2026-09-22 — `A-17` supersedes that
`Σ terms`: in force it reads `164` (`43 + 23 + 8 + 11 + 43 + 24 + 12`), `P-IM-47` alone re-priced `74 ⇒ 11`; `Σ caps`
is untouched at `350` (§13.2, §16.5).)***

| figure | value | instrument |
| --- | --- | --- |
| `P-IM-44`'s terms | **`43` ≤ `50`** (`42 ⇒ 43`; the round-4-time `42` is superseded by R4-3's fourth term — AUTH-R5-2) — **the round-4-time record: in force (§16.6) its terms read `49` ≤ `50`** | its own printed terms: `40` matrix cases + `1` route-table check + `1` bin source-text sweep + **`1` five-move textual-order check** (AUTH-R4-3) — **plus the `6` near-miss spelling cases §16.6 names, `= 49`** |
| `P-IM-45`'s terms / probes | **`23` ≤ `40`**, probes **`11`** (`10 ⇒ 11`) — **the round-4-time record: in force (§16.6) its terms read `35` ≤ `40`** | its own corpus: the **eleven** presentation failures of §4.6 (`11` probes) + `10` forbidden-content sweeps + `2` absence/media-type checks, the `C(11,2) = 55` pairs as sub-checks (AUTH-R4-7; pair legs re-stated as a family over the eleven by AUTH-R5-7) — **plus the `12` generated wrong-token draws §16.6 names, `= 35`** |
| `P-IM-47`'s terms | **`74` ≤ `75`** (`73 ⇒ 74`) | its own printed terms: `64 + 1 + 2 + 1 + 1 + 1 + 3 = 73` + **`1` hand-over-helper signature/error-channel check** (AUTH-R4-2) — **the round-4-time record: `A-17` (AUTH GREEN-STAGE FIX, 2026-09-22) re-priced its terms to **`11` ≤ `75`** (`74 ⇒ 11`), the `64` charset checks being sub-checks inside ONE charset case (`1 + 1 + 2 + 1 + 1 + 1 + 3 + 1 = 11`), and **§16.6 (AUTH GREEN-STAGE RECONCILE, 2026-09-22) re-prices them once more to `12` ≤ `75`** (`11 ⇒ 12`) with its **`1` frame-injectivity corpus** as the tenth case (`1 + 1 + 2 + 1 + 1 + 1 + 1 + 3 + 1 = 12`) — the in-force reading (§13.1 note 2's table, §13.2, §13.5, §15, §16.6)** |
| `P-TP-10`'s terms | **`12` ≤ `55`** — **the round-4-time record: in force (§16.6) its terms read `13` ≤ `55`** | its own chain `1 + 1 + 2 + 5 + 1 + 1 + 1 = 12`, whose **seventh** term is the `StoreError::from_wire` known-code positive control, now **named** in the invariant and counted in note 2's table (AUTH-R4-5) — **plus the `1` one-site instrument self-test §16.6 names, `= 13`** |
| `Σ terms` / `Σ caps` | **`227` / `350 ≤ 400`**, max cap **`75 ≤ 100`** | `43 + 23 + 8 + 74 + 43 + 24 + 12 = 227`; §13.2's element-wise cap vector (**unchanged** — no cap moved this round). **The in-force reading (§16.6, AUTH GREEN-STAGE RECONCILE, 2026-09-22): the executed Σ is **`187` / `350 ≤ 400`**: `49 + 35 + 8 + 12 + 44 + 26 + 13 = 187` (`49 + 35 = 84; 84 + 8 = 92; 92 + 12 = 104; 104 + 44 = 148; 148 + 26 = 174; 174 + 13 = 187`), every case `≤` its own cap (`49 ≤ 50`, `35 ≤ 40`, `8 ≤ 45`, `12 ≤ 75`, `44 ≤ 45`, `26 ≤ 40`, `13 ≤ 55`) and the cap vector still `[50, 40, 45, 75, 45, 40, 55]` (§13.2, §13.5, §15, §16.6)** — the `227` and `164` readings above are the round-4-time and `A-17`-time dated records |
| the seam's items | **6**, in ONE numbering, with **five of them lib-visible and one private by design** | §0's SEAM-ITEM NUMBERS marker; §4.4's item block; §13.1 `P-IM-48`; §15 — four printings, **one** list (AUTH-R4-2/R4-4) |
| the boot's order | **five moves**, instrumented | `P-IM-44`'s textual-order limb over the bin's own source (needle positions; 1 case) — AUTH-R4-3, with the `try_from_declared_bytes` needle positioned by its **first** occurrence (the constructor occurs **twice**: move 2 before the wrap, move 4's re-derivation after it — AUTH GREEN-STAGE FIX, 2026-09-22) |
| the `Command::new` sweep | **`18` = 16 bin sites + 1 `a1` re-exec + 1 `gnosis-eval` spawn** | the `tests/` sweep's own matches, each classified by target expression (§2.7; AUTH-R4-8) |
| the presentation forms | **`11`** (`10 ⇒ 11`) | §4.6's own list — ten forms + the repeated-header form (AUTH-R4-7) |
| the priced-and-refused alternatives | **`15`**, scoped (`14 ⇒ 15`, AUTH-R5-3) | the refusals **this list names**, chained ONE group per §-home: `2 + 1 + 2 + 1 + 2 + 4 + 1 + 1 + 1 = 15` (§15's alternatives row; AUTH-R4-6 scoped the cell, AUTH-R5-3 re-derived its chain to the named total) |
| the battery's row count | **`SIX ⇒ SEVEN`** (`1 + 6 = 7`) — **unmoved this round** | §3.6's own two tables (§9.3) |
| the `src/` cells | **6** (5 edits + 1 pin) — **unmoved this round** | §15's `src/`-cell row (the one home) |

**What this round could NOT reproduce, carried as gaps rather than omitted:** (1) **the round-4 report's own text** — it
is the supervisor's filed record, not in this file, so the nine findings' *wording* is summarised here rather than
quoted; the two adjudications are implemented **as ruled** and their old→new text is in the table above. (2) **The
tails of the long register/§15/§16.1 rows** were, once again, verified by **needle presence** and by **whole-cell
replacement at their heads** — see the read-reach disclosure in §16.1 (AUTH-R3-10) — so a later reviewer comparing a
row end-to-end must re-read the row itself; where a round-4 edit had to reach a row's tail, the edit was made **at the
head of the same cell** and the affected tail region is named in the finding's own row above. (3) **The `18`th
`Command::new` site's surrounding lines** (`tests/eval_harness.rs:802`) were **not** read by this role — the site, its
target expression and its file are taken from the round's own measurement, and the **reason** it carries no token
obligation is derived from what `CARGO_BIN_EXE_gnosis-eval` is (a different binary), not from a re-measurement.
(4) **The `:554` / `:593-633` line citations** are taken from the round's own finding and re-checked against this
file's **structure** (the OFF-scope clause and the rejected-alternative paragraph), not re-counted line-by-line — the
**clause names** (*"the OFF-scope clause"*, *"the rejected-alternative paragraph"*) are the anchors, per this repo's
standing rule. (5) **No tree-side measurement was re-run by this role** — it holds no shell — so every `file:line`,
census and pair figure above is re-derived from this file's **own terms** (which is what §15's table exists for), not
re-measured; the two figures whose instruments are tree-side (`18` `Command::new` matches; the `a1`/`eval_harness`
target classifications) are **quoted from the round** and flagged as such in (3). **(POST-GREENS ADDITION — not a round-4
gap: `AUTH-R5-10`'s own disclosure, appended at the post-greens documentation review.)** §4.4's bin-call block was corrected to the
shape the landed bin uses (the hand-over's value **re-derived from the same declared bytes** after the wrap, because
the wrapper consumes the move-2 binding and `AuthToken` is **not** `Clone`), and every cell that quotes the shape was
made consistent with it — §6.1 row 2, §8.3 (the five-move bullet and its instrument sentence), §13.1 `P-IM-44`'s
textual-order limb, and §15's ordering/wrapper-call-site rows, all anchored at text this pass read verbatim before
replacement. **What this pass could NOT do, stated rather than implied:** the **tails** of §13.1's `P-IM-44` and
`P-IM-47` rows (past the ~2000-character line cap, §16.1's READ-REACH DISCLOSURE) were **not** read end-to-end, so a
needle-order clause living in `P-IM-44`'s observable tail that reads *"the constructor appears exactly once in the
bin"* was **not** located or edited directly — instead the **in-force count is stated at the readable sites** (§4.4's
in-force reading paragraph, §8.3's instrument sentence, §13.1 `P-IM-44`'s invariant cell and §15's ordering row), each
of which now says **two occurrences, exactly one before the wrap**, and each of which **supersedes** any such tail
clause by name. A later pass that reads those tails must reconcile them with this clause and re-read the row. **No
`src/`, `tests/`, `Cargo.toml` or tracker byte was touched by this fix** — the correction is confined to this file.

### 16.4 Round 5 — the gate's 9 findings (`AUTH-R5-1`…`AUTH-R5-9`), landed in ONE remand

**Round 5's verdict, recorded here for the same reason §16.1–§16.3 record theirs:** the gate returned **9 findings — 1
MUST-FIX, 5 SHOULD-FIX, 3 NOTE** — all of them **mechanical labelling / figure / hygiene residue**, with the verdict's
own clause *"no re-derivation of any criterion is needed"*. Every finding is landed in this pass; **no criterion's
substance moved**, and **no cap, term, or oracle claim moved** (the terms stand at `43, 23, 8, 74, 43, 24, 12`,
`Σ = 227 ≤ 350`; the caps stand at `[50, 40, 45, 75, 45, 40, 55]`, `Σ = 350 ≤ 400`). ***(AUTH GREEN-STAGE FIX,
2026-09-22 — `A-17`: the caps half of that sentence still holds exactly; the terms half is the **round-5-time record**,
since the green-stage pass re-prices `P-IM-47` alone (`74 ⇒ 11`), so in force the terms read
`43, 23, 8, 11, 43, 24, 12` with `Σ = 164 ≤ 350` (§13.2, §15, §16.5). ***(AUTH GREEN-STAGE RECONCILE, 2026-09-22 —
§16.6: the terms are re-priced once more, to `49, 35, 8, 12, 44, 26, 13` with `Σ = 187 ≤ 350`, because the corpora were
widened; both earlier readings above are dated records, and the caps half of the sentence still holds exactly.***)***

| finding | what moved (old → new) | where (this file) |
| --- | --- | --- |
| **`AUTH-R5-1`** (MUST-FIX — **the seat's item numbering**) | `:697` printed *"The seam's **SIXTH** item — the fallible, lib-visible token constructor"* and `:704` its code comment *"the seam's item **(6)**"*, so the **constructor** was item (2) in §4.4's item block eleven lines above and item (6) here — and item (6) is also the **wrapper**; §6.1's cell then asserted *"no cell numbers the wrapper (5) or the constructor (6)"*, which was **false of the bytes**. **Landed:** both sites renumbered to §0's pin — **`(2)`** — with the round-2/round-3-time *"SIXTH item"* spelling **labelled as that time's record and kept only at §0/§16**; §6.1's sentence **replaced** by the true statement (constructor **(2)**, wrapper **(6)**, the superseded pairing surviving only as §0's dated record). **The ordinal sweep's result is §16.4's own table below** | §4.4 (the item-(2) paragraph + its code comment), §6.1 row 1 |
| **`AUTH-R5-2`** (SHOULD-FIX) | §13.1 note 2's AUTH-R2-6 clause priced `P-IM-44` at **`42`** (its own chain `40 + 1 + 1`), while note 2's table, §13.2 and §16.3 print **`43`** — R4-3's `+1` five-move-order limb was missing from the clause. **Landed:** the clause's fourth term is printed and its sum reads `40 + 1 + 1 + 1 = 43`, so **the row has ONE terms value in force**; the `42` survives only inside AUTH-R4-3's own old→new record (labelled there as that round's record) | §13.1 note 2 (two clauses), §16.3's AUTH-R4-3 cell |
| **`AUTH-R5-3`** (SHOULD-FIX) | §15's alternatives cell printed **`14`** while the cell's own enumeration named **fifteen** refusals, and its chain (`2 + 1 + 1 + 1 + 1 + 3 + 1 + 1 + 1 = 12`, `+ 2 = 14`) both double-counted two entries already inside the `12` and left §5.3 (i), §5.3 (iii) and §8.3 in **no** group. **Landed — the re-derive form, stated once:** the value is **`15`**, and the chain is re-derived **ONE group per §-home** — `2 + 1 + 2 + 1 + 2 + 4 + 1 + 1 + 1 = 15` ✔ (the superseded chain is printed beside it, with the reason). §16.3's figures row agrees at **`15`** (`14 ⇒ 15`) | §15 (the alternatives row), §16.3's AUTH-R4-6 cell + figures table |
| **`AUTH-R5-4`** (SHOULD-FIX) | §6.3's F-15 marker read *"the count stays `9`"* while §15, §1 item 8 and §6.3's own header read **`10`**. **Landed:** **`10`** in force, with the `9` labelled as the **pre-F-11** count and kept only as that record | §6.3's F-15 marker |
| **`AUTH-R5-5`** (SHOULD-FIX) | **three table rows were physically wrapped** — §1's hermeticity-plan row (2 lines), §6.1's **row 1** (the seam's edit cell, 16 lines) and §13.1's **`P-IM-44`** row (2 lines) began `\| ` and did not end with `\|`, their content continuing on following lines, which broke three load-bearing tables structurally. **Landed:** all three are **joined onto one physical line each**, in the file's own convention — so **every `\| `-starting line in the file now ends with `\|`** and the whole-file sweep for `^\| .*[^\|]$` returns **no** matches. **In passing, two inline code spans inside §6.1 row 1 were repaired:** its `pub fn` fragments for items (3) and (4) carried an **unclosed backtick** each (`` `pub fn `` opened a span that the row's join would otherwise have let swallow the following words); both now read `` `pub fn `generate_declared_secret() … `` / `` `pub fn `write_secret_line … ``. **No figure, count or clause in that cell changed** | §1 item 7, §6.1 row 1, §13.1 `P-IM-44` |
| **`AUTH-R5-6`** (SHOULD-FIX) | `P-IM-44`'s observable limb (c) carried *"must find **exactly one** `` `wrap_with_transport*: `` exactly **one** `wrap_with_transport_auth` call in the bin …"* — a stray `*` truncated a code span and duplicated the clause. **Landed:** the fragment is **deleted**, so the limb reads as one clause; the surviving half carries the intended needle (`exactly **one** `wrap_with_transport_auth` call in the bin, **FALLIBLE** …) | §13.1 `P-IM-44`'s observable |
| **`AUTH-R5-7`** (NOTE) | `P-IM-45`'s **pair-leg count** read `10 × 2 = 20` while the same sentence claimed *"every pair among the **eleven**"*, and note 2's convention sentence still said *"its `10` probes"*. **Landed:** the pair legs are stated as a **sub-check family over the ELEVEN** — **`C(11,2) = 55`** (i.e. `11 × 10 ÷ 2`) — in the row's observable, note 2's table and the convention sentence; the convention sentence's `10 probes ⇒ 11 probes` is corrected. **No term, cap or oracle claim moved: the priced terms stand at `11 + 10 + 2 = 23 ≤ 40`** | §13.1 `P-IM-45` + note 2 (the convention sentence and the table row), §16.3's figures table |
| **`AUTH-R5-8`** (NOTE) | §16.3's `AUTH-R4-2` cell prints the **pre-pin** ordinals (*"the seam's items **(2) generator** and **(3) hand-over helper**"*) with no translation note, while §16.2 carries one. **Landed:** a §16.2-style **`ITEM-NUMBER NOTE`** is added at the head of §16.3's table, stating the mapping to the canonical set — **(3)** `generate_declared_secret`, **(4)** `write_secret_line` — with the cell kept verbatim as the round's record | §16.3 (the new ITEM-NUMBER NOTE) |
| **`AUTH-R5-9`** (NOTE) | §16.1's corrected citations (`:554`, the `AUTH-R4-9` landing; `:593-633`) did **not** resolve post-remand. **Landed:** re-pointed, and cited **by clause name as well** (the file's standing rule) — the negation is at **`:571`** (the finding's own `:573` two lines below) and the rejected-alternative paragraph at **`:680-692`**; the round-4 pair is printed beside them and labelled as not resolving. **The reviewer's `:682-695` did not resolve to the paragraph's own opening line either** — disclosed as a gap below, and **every one of these numbers is labelled as this pass's reading rather than a contract token**, since two of the criteria in this same pass were themselves line-number-sensitive | §16.1 (`AUTH-R2-5` cell), §16.3's AUTH-R4-9 cell |
| **`AUTH-R5-10`** (GREEN-STAGE FIX — **§4.4's bin-call block could not compile**) | §4.4's step-14b block printed ONE `AuthToken` binding moved into `wrap_with_transport_auth(router(store), token)` and then borrowed at the hand-over (`write_secret_line(&mut std::io::stdout(), &token)?`) — but the wrapper takes `token` **by value** and `AuthToken` is **not `Clone`** (§7.4), so the move-4 borrow of a **moved** binding **cannot compile**. The Implementer disclosed it at the green pass; the landed bin instead keeps the FIVE-move order by **RE-DERIVING** the hand-over's own value from the same declared bytes through the same constructor, after the wrap succeeds. **Landed — the snippet corrected and the reading stated once:** §4.4's block now prints move 2's validation binding (consumed by move 3) **and** move 4's `try_from_declared_bytes(&bytes)` re-derivation, followed by a **GREEN-STAGE FIX** marker naming the reason and an **in-force reading** paragraph (*the declared bytes are the single source; the frame's value is derived through the same constructor at the hand-over step; the ordering invariant and the "no token byte before a successful wrap" rule are unchanged; still exactly ONE generation site and ONE encode site*); **propagated:** §6.1 row 2(b), §8.3's five-move bullet + its instrument sentence, §13.1 `P-IM-44`'s textual-order limb (the constructor needle is now positioned by its **FIRST** occurrence, the count reading **two occurrences, exactly one before the wrap**), §15's five-move-order row, its wrapper-call-sites row and §16.3's figures row. **The superseded single-binding snippet is kept as the dated record inside the marker.** **No pinned clause moved:** the seam's six items and their spellings, the error type, the trigger homes, the `401`'s bytes, the register (7 rows, ids, kinds, caps `[50, 40, 45, 75, 45, 40, 55]`, `Σ = 350 ≤ 400`, the terms `43/23/8/74/43/24/12`), the `18`/`21`/`22` censuses and every other figure are untouched **— with ONE green-stage correction to that terms list: in force it reads `43/23/8/11/43/24/12` (`Σ = 164`), `P-IM-47` alone re-priced `74 ⇒ 11` because its `64` charset checks are sub-checks inside its one charset case (AUTH GREEN-STAGE FIX, 2026-09-22 — `A-17`; §13.2, §16.5), and the cap vector is untouched** | §4.4 (the corrected block + the GREEN-STAGE marker + the in-force reading paragraph), §6.1 row 2, §8.3, §13.1 `P-IM-44`, §15 (the ordering, wrapper-call-site and figures rows), §16.4 (this cell) |

**The ordinal sweep for `AUTH-R5-1` — every site where an ordinal is used of a seam item, what is in force there, and what changed (the MUST-FIX's own report):**

| site | the ordinal it prints | in force | changed? |
| --- | --- | --- | --- |
| §0's SEAM-ITEM NUMBERS marker (`:123-130`) | the pin itself: (1) `AuthToken` · (2) constructor · (3) generator · (4) helper · (5) comparator · (6) wrapper | **the pin** | no — it is the home |
| §0's round-2 marker (`:117`) | *"as item (6)"* for the constructor | dated record, labelled *"superseded by round 3"* | no — kept as the round-2-time record it says it is |
| §4.4's item block (`:612`) | `item (2): the fallible, lib-visible constructor` | **(2)** ✔ | no — already canonical |
| §4.4's item block (generator (3) `:615`, helper (4) `:621`, comparator (5) `:625`, wrapper (6) `:630`) | generator (3), helper (4), comparator (5), wrapper (6) | **(3)/(4)/(5)/(6)** ✔ | no — already canonical |
| §4.4's item-(2) paragraph (`:695-697`) | was *"The seam's **SIXTH** item — the fallible, lib-visible token constructor"* | **(2)** | **YES — renumbered (R5-1)** |
| §4.4's item-(2) code comment (`:704`) | was `// src/auth.rs — the seam's item (6): lib-visible, re-exported…` | **(2)** | **YES — renumbered (R5-1)** |
| §4.4's exemption paragraph (`:634`, `:649`) | `item (5)` = the comparator | **(5)** ✔ | no |
| §4.4's error-type paragraph (`:656` region: *"signature half of items (2), (3) and (6)"*, *"returned by item (2)"*, item (3), item (4)) | *"signature half of items (2), (3) and (6)"*; *"returned by item (2)"*; item (3); item (4) | **(2)/(3)/(4)/(6)** ✔ | no |
| §4.4's rejected-alternative paragraph (the clause *"the FALLIBLE constructor … as the seam's item (2)"*, and *"the generator (which calls item (2) internally)"*) | *"the FALLIBLE constructor … as the seam's item (2)"*; *"the generator (which calls item (2) internally)"* | **(2)** ✔ | no |
| §8.1's trigger-1 clause (the *"§4.4's item (2)"* / *"calls item (2) internally"* spellings) | *"§4.4's item (2)"*; *"calls item (2) internally"* | **(2)** ✔ | no |
| §4.4's rejected-alternative paragraph (`:682`) and §8.1's later note (`:1284`) | the round-2/round-3 writing *"that numbered it '(6)'"* | dated record, labelled *"is that time's record"* / *"not that rejected item"* | no |
| §6.1 row 1's *"the six, counted"* clause | `(2)` constructor · `(3)` generator · `(4)` helper · `(5)` comparator · `(6)` wrapper | canonical | no |
| §6.1 row 1's closing sentence | was *"no cell numbers the wrapper (5) or the constructor (6)"* | **replaced** by the true statement (constructor (2), wrapper (6); the superseded pairing only at §0) | **YES — made true (R5-1)** |
| §7.1 (`:1135`, `:1139`) | generator = item (3); *"of item (2)"* for the constructor | **(3)/(2)** ✔ | no |
| §7.1's fallibility bullet (`:1177`, `:1181`) | *"the `getrandom` call inside item (3)"*; *"pass through item (2)"* | **(3)/(2)** ✔ | no |
| §7.2's helper clause (`:1199`) | helper = item (4) | **(4)** ✔ | no |
| §8.1 (`:1286`, `:1289`) | *"§4.4's item (2)"*; *"calls item (2) internally"* | **(2)** ✔ | no |
| §13.1 `P-IM-44`'s invariant | generator (3), helper (4) — with the standing *"read the names"* rule | **(3)/(4)** ✔ | no |
| §13.1 `P-IM-47`'s invariant | generator (3), helper (4) | **(3)/(4)** ✔ | no |
| §13.1 `P-IM-48`'s invariant | (1)…(6) in the canonical order | canonical | no |
| §14 item 3 | constructor = *"the seam's item **(2)**"*; *"item (3)"*, *"item (4)"* | **(2)/(3)/(4)** ✔ | no |
| §15's seam-items row | (1)…(6) in the canonical order | canonical | no |
| §16.1's AUTH-R2-5 cell | *"the seam's item **(2)**"* for the constructor (after AUTH-R4-4) | **(2)** ✔ | no |
| §16.2's ITEM-NUMBER NOTE | states the round-2/round-3 pre-pin ordinals and their translation | labelled translation | no |
| §16.2's AUTH-R3-2 / AUTH-R3-8 cells | *"added as the seam's item (6)"*; *"the fallible constructor is item (6)"* | round-3-time record — covered by §16.2's own NOTE, which maps *"item (6)"* → the **constructor** for that section | no — the note makes the section readable |
| §16.2's one-home table, *"the generation site"* row (`:2041`) | generator = item (3); *"the generator calls item (2) `try_from_declared_bytes` internally"* | **(3)/(2)** ✔ | no — pre-existing, already canonical |
| §16.2's one-home table, *"the frame / encoding / lifecycle"* row | helper = item (4) | **(4)** ✔ | no |
| §16.3's one-home table, *"the generation site"* row (`:2123`) | generator = item (3); *"it calls item (2) internally"* | **(3)/(2)** ✔ | no |
| §16.3's AUTH-R4-3 / AUTH-R4-4 cells | *"(2) generator"*, *"(3) hand-over helper"* (pre-pin); the canonical set in the AUTH-R4-4 cell | **covered by §16.3's new ITEM-NUMBER NOTE (R5-8)**, which maps them to (3)/(4) | no change to the cells; the note is new |
| §16.3's AUTH-R4-9 cell | pre-pin citation, as that round's record | labelled | no |
| §16.3's one-home table (its *"seam's six items, spelled"*, *"trigger 1's home, and the guard"* and *"comparator"* rows) | (1)…(6) in the canonical order; the constructor's `Err` by name; item (5) | canonical / **(2)/(5)** by name ✔ | no — pre-existing, already canonical |

**Verdict of the sweep:** after this pass **every site that uses an ordinal of a seam item either prints §0's canonical
numbering or is explicitly labelled as an earlier round's dated record with its translation given in the same section**
(§0's markers, §16.2's NOTE, §16.3's new NOTE). **No site pairs the constructor with (6) or the wrapper with (5) in
force.**

**The hygiene sweeps this pass ran, with their results:**
- **Wrapped table rows.** The sweep for `^\| .*[^\|]$` returned **three** lines before the pass (§1 item 7's
  hermeticity row, §6.1 **row 1**, §13.1's `P-IM-44` row) and returns **none** after it — **every `| `-starting line in
  the file now ends with `|`** and **no row is truncated by a hard wrap**. *(The sweep's own reach, stated so a later
  reviewer does not over-read it: it reports the **opening segment** of a wrapped row — the continuation lines do not
  begin `| ` and so are not themselves matches. §1's and §13.1's rows were one continuation line each; §6.1's row 1 was
  **sixteen** physical lines and is now **one**.)*
- **The pair-leg family.** Every occurrence of the superseded `10 × 2` pair count now reads **`C(11,2) = 55`**, except
  §16.2's pre-remand quote (*"its own observable named `10 + (10 × 2) + 10 = 40`"*), which is a verbatim quote of the
  round-1 state and stays.
- **The `docs/`-cell count.** `9` occurs nowhere as a `docs/`-cell count in force; §6.3's F-11/F-15 markers read `10`
  with the `9`s labelled as pre-F-11 records.
- **The alternatives cell.** One value (**`15`**) and one arithmetic, in §15 and in §16.3's figures table.

**What this round could NOT reproduce, carried as gaps rather than omitted:** (1) **The reviewer's line citations did
not resolve.** `AUTH-R5-9`'s *"the negation is at `:573`, the rejected-alternative paragraph at `:682-695`"*: the
rejected-alternative paragraph **opens at `:680`** (`:680-692`), not at `:682` — so the finding's second citation was
off by two lines and its upper bound overran the paragraph by three; and the negation sits at **`:571`** at this pass's
close, the finding's `:573` being two lines below it (in a file this one grew, every line number printed anywhere is a
convenience). Both are now cited **by clause name as well as by line**, per this file's standing rule, and the round-4
pair (`:554`/`:593-633`) is printed beside them as not resolving. **This gap is the pass's own residual for the
line-number class of claim** — no criterion is left with two printed readings by it, because the clause names are the
anchor and the numbers are labelled as such in both cells. (2) **The long-cell read reach is unchanged** (§16.1's
READ-REACH DISCLOSURE, AUTH-R3-10): this role's read tool returns ~2000 characters per line, so the **tails** of §13.1's
register rows, §15's figure rows and §16.1–§16.3's finding rows were verified by **needle presence**, not read
end-to-end. Concretely, **the seven `strat:` ids and the seven tags in §13.1's own column cells could not be read
directly** — the columns sit past the truncation point on rows this long. What this pass verified instead: the table
header carries both columns; §13.3 states the seven tags are `AUTHIM44`…`AUTHIM48`, `AUTHSM12`, `AUTHPTP10`, pairwise
distinct; §16.3's register-observables row repeats that tag list; the two `strat:` ids that **are** legible in §13.1
(`P-IM-45`'s `strat:auth-no-oracle`, `P-TP-10`'s `strat:auth-transport-code-disjoint`) match §15/§16.2's claims, and
the remaining five are **reported as unverified-by-direct-read here rather than asserted clean** (this is the same gap
class §16.1's disclosure names, and the remedy remains the same: re-read the row). (3) **`AUTH-R5-6`'s own needle, verified after the fix:** the limb now reads *"must find exactly **one**
`wrap_with_transport_auth` call in the bin, **FALLIBLE** …"* — one clause, one code span, no stray `*`; the fragment
`\`wrap_with_transport*:` occurs **nowhere** in the file after this pass. (4) **The long rows' tails are still only
needle-verified** (gap 2 above), so a figure or clause that lives in the un-read tail of §13.1's `P-IM-44`/`P-IM-48`
rows or §6.1's row 1 was **not** read end-to-end by this pass — the joins (R5-5) preserved their bytes, and the
ordinal/term/count edits each carried an anchor read verbatim before replacement. (5) **No tree-side measurement was
re-run** — this role holds no shell (its tool wall is read/search plus doc writes), so every `file:line`, census and
pair figure above is re-derived from this file's own terms, not re-measured. ***(AUTH GREEN-STAGE RECONCILE,
2026-09-22 — §16.6: the executed terms this section and §16.5 print (`43, 23, 8, 11, 43, 24, 12`, `Σ = 164`) are
superseded by the widened corpora's counts (`49, 35, 8, 12, 44, 26, 13`, `Σ = 187`); both earlier readings are kept as
dated records, and a later pass that reads the un-read tails must reconcile them with §16.6 the way §16.5's gap 1
says. ***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — §16.6's `49, 35, 8, 12, 44, 26, 13` / `187` pair is
itself superseded in turn by that unit's `51, 35, 8, 12, 46, 26, 13` / `191`, with the cap vector
`[51, 40, 45, 75, 46, 40, 55]` / `Σ caps = 352`; all three readings are kept as dated records, §16.6's
CAP AMENDMENT marker being the in-force home.***)***

---

### 16.5 The green-stage spec pass — the gate-4 review's four spec-side findings (`A-17`, `A-16`, `A-15`, `A-9`), landed in ONE pass

**This pass's verdict, recorded here for the same reason §16.1–§16.4 record theirs:** the gate-4 review returned its
findings against a **green** unit, and this pass lands its **four spec-side** ones in the contract — **one re-pricing
(`A-17`), one target reconcile (`A-16`), one coverage gap recorded (`A-15`) and one green-stage pointer (`A-9`)**.
**No criterion's substance moves, no cap moves and no pinned clause moves:** the caps stand at `[50, 40, 45, 75, 45,
40, 55]`, `Σ caps = 350 ≤ 400`, max `75 ≤ 100`; the register's **ids, kinds, `strat:` ids and tags** are untouched, and
so are the seam's six items and their spellings, the error type, the trigger homes, the `401`'s bytes and the
`18`/`21`/`22`/`16`/`10`/`11`/`15` censuses. **What moves is `P-IM-47`'s terms (`74 ⇒ 11`) and, with them, the layer's
executed Σ (`227 ⇒ 164`)** — the caps' own arithmetic is deliberately **not** touched. ***(Both figures are this
pass's record: the corpora-widening window re-prices them again to `12` and `187` — §16.6 below, which is the
in-force reading of this table's two rows.***)***

| finding | what moved (old → new) | where (this file) |
| --- | --- | --- |
| **`A-17`** (the over-strong / derivation mismatch — **the pass's main correction, adjudicated as ruled**) | `P-IM-47` priced the token's **`64` character positions as `64` cases**, while §13.1 note 2's convention fixes *"one executed case = one generated instance the row counts"* with a matrix/sweep walked as **sub-checks inside** the case — so the row's terms read **`74`** and the layer's executed Σ **`227`**, both in a unit the convention does not use. **Landed: the convention and the row are made to agree on the CONVENTION'S unit** — the `64` charset checks become **sub-checks inside ONE charset case**, the row's terms read **`11`** (`1 + 1 + 2 + 1 + 1 + 1 + 3 + 1`), and the layer's executed Σ re-derives element-wise to **`164`**. **The caps do NOT move** (`[50, 40, 45, 75, 45, 40, 55]`, `Σ = 350 ≤ 400`, max `75`), and neither do the row's id, kind, `strat:` id or tag. **The false rationale is corrected too:** the *"enumerated by the contract itself, so their caps sit just above their terms"* inference (the rationale the reviewer quoted) is **superseded** — a cap is denominated in **cases**, so an enumerated obligation (`64` positions, `132`/`154` pairs) is a **sub-check** count, and the two caps are deliberately loose above their case counts | §13.1 `P-IM-47`'s invariant cell (its terms stated **at the row's head**, superseding the row's tail clause by name), §13.1 note 2 (the convention + its consequence list + its table), §13.1's *"Why two caps are large"* paragraph, §13.2 (the element-wise chain + the per-row cap rationale), §13.5 item 2, §15 (the new executed-terms row), §16.2/§16.3/§16.4's records |
| **`A-16`** | §12 item 2/item 6 printed *"the three new targets"* and *"`53 ⇒ 56`"*. **Landed:** the blind target `tests/blind_auth_transport_greens.rs` **does not exist yet** (it is **gate 5's artifact**, §6.2 row 3), so at the green pass **two** of the three targets exist (`tests/gnosis_server_transport_auth_conformance.rs`, `tests/props_auth.rs`) and the suite runs **`55`** targets (`53 + 2 = 55` ✔); **the `56` is reached when the blind target lands** (`55 + 1 = 56` ✔) and **nothing else is owed** — **and the two landed targets' paths are the landed names: `tests/auth_transport_conformance.rs` and `tests/props_auth.rs`** ***(AUTH GREEN-STAGE FIX, 2026-09-22 — GATE-5 BLIND-SET FIX, `RED-3`/`autg35`: this row's `tests/gnosis_server_transport_auth_conformance.rs` is the **SUPERSEDED SPELLING** and is kept verbatim as this pass's dated record; **in force the on-path target's path is `tests/auth_transport_conformance.rs`**, which is the name **`Cargo.toml`'s own `AUTH` block** carries (`Cargo.toml:207`/`:221`), and the old spelling **resolves to no file**. **The target exists** — it is one of the **two** landed new targets — so this row's own figure is unmoved: **`55`** at the green pass (`53 + 2 = 55` ✔) and **`56`** when the blind target lands (`55 + 1 = 56` ✔). Corrected at §6.2 row 1 (with its own dated marker), §6.2's new row 15 (the dated record), this row and §15's *new test targets* row; the header's green-stage bullet and §12 items 2/6 carry the same spelling and are read as the corrected name.***)*** | §12 items 2/6 (the superseded wording kept verbatim inside the markers), §15's two target rows, the header's green-stage bullet, §6.2 rows 1/15 |
| **`A-15`** | the coverage gap the review found: **no spawned durable boot ever presents the token** — the **five `blind_dd1_*` spawns** read the hand-over line into an **unused variable**, and **every token-presenting helper env-removes `GNOSIS_SERVER_STORE_PATH`** — so the `401` matrix is exercised **only against an in-memory bin** and *auth on in durable mode* is **assumed from the shared router, not observed**. **Landed as a coverage record**, with **both closing instruments named** (a durable-backed bin in the live row; or a lib-level assertion on the shared router) **and with the verdict that `R-L10` does NOT cover it as written** (its criterion (i) spawns with `GNOSIS_SERVER_STORE_PATH` removed, and no criterion re-spawns a durable bin) | §9.2 note 6 (new) |
| **`A-9`** (the gate record) | the unit now has a **green-stage record** being written by the supervisor (`archive/reviews/2026-09-22-auth-*.md`; the **greens carrier is gate 5's**), and the contract carried **no pointer** to its figures. **Landed:** a header pointer — **red `8` compile errors / `0` assert-red; conformance `8/8`; `props_auth` `8/8` with `7` rows HELD; suite `1077 passed / 0 failed / 1 ignored` on `55` targets; `clippy` `0`; `fmt` `0`** — labelled as **the pass's reading**, so a third party can check the DONE row against this contract | the header's **green-stage** bullet, §16.5 |

**Figures this pass re-derived, each with its own terms (and the register re-checked, cell by cell):**

| figure | value | its own terms |
| --- | --- | --- |
| `P-IM-47`'s terms | **`12` ≤ `75`** (`11 ⇒ 12`; the `74 ⇒ 11` of `A-17` is that pass's record) | its re-priced terms, printed in §13.1 note 2's table and at the row's head: `1` charset case (the `64` charset checks as sub-checks inside it) + `1` round-trip + `2` generation draws + `1` frame-bytes case + **`1` frame-injectivity corpus (its `C(8,2) = 28` pair legs as sub-checks — AUTH GREEN-STAGE RECONCILE, 2026-09-22)** + `1` failing-writer arm + `1` generation-`Err` arm + `3` residence sweeps + `1` hand-over-helper signature/error-channel check = `1 + 1 + 2 + 1 + 1 + 1 + 1 + 3 + 1 = 12`. ***(`A-17`'s `11` = `1 + 1 + 2 + 1 + 1 + 1 + 3 + 1` is that pass's dated record, superseded by the widened frame corpus.)*** |
| the layer's **executed Σ** / `Σ caps` | **`187` / `350 ≤ 400`** | `49 + 35 + 8 + 12 + 44 + 26 + 13` = `49 + 35 = 84; 84 + 8 = 92; 92 + 12 = 104; 104 + 44 = 148; 148 + 26 = 174; 174 + 13 = 187` — **the six rows other than `P-IM-46` widened and `P-IM-47`'s tenth limb counted (AUTH GREEN-STAGE RECONCILE, 2026-09-22; §13.2, §16.6)**; §13.2's `227` and `164` chains are the round-4-time and `A-17`-time records. **The reading `174` does NOT reproduce from these terms and is NOT printed as in force:** `174` follows from putting `11` in place of the `64` *inside* `A-17`'s row while **still counting that row's other ten terms separately** (a row priced `21`), which is not the re-pricing that finding asked for — `A-17`'s row is `11`, and this pass's is `12`, so the layer's Σ is `187` and never `174`. |
| the register, re-checked this pass | **`7` rows · `IM 5 · SM 1 · TP 1` · caps `[50, 40, 45, 75, 45, 40, 55]` · `Σ caps = 350 ≤ 400` · max `75 ≤ 100` · terms `12` for `P-IM-47` (`11 ⇒ 12`, §16.6's reconcile) · `7` distinct `strat:` ids · the `7` tags `AUTHIM44`…`AUTHIM48`, `AUTHSM12`, `AUTHPTP10`** | §13.1's own cap/`strat:`/tag cells read element-wise + §13.3's tag rule; **no id, kind, cap, `strat:` id or tag moved by this pass** — and the six seam items and spellings, the error type, the trigger homes, the `401`'s bytes and the `18`/`21`/`22`/`16`/`10`/`11`/`15` censuses are untouched (gap 6 below states the read-reach limit of this re-check; **the executed terms this cell printed as `43, 23, 8, 11, 43, 24, 12` are superseded by §16.6's `49, 35, 8, 12, 44, 26, 13`, and this pass's own `11` for `P-IM-47` is that pass's dated record** — §16.6's register-re-check row is the in-force one) |
| the suite's targets at the green pass | **`55`; `56` when the blind target lands** | `53` landed + the `2` landed new targets = `55` ✔; `+ 1` blind (gate 5's artifact) = `56` ✔ (§12 item 6) |

**What this pass could NOT pin, carried as gaps rather than omitted:** (1) **§13.1's `P-IM-47` row's own tail** (past
this role's ~2000-character per-line read cap, §16.1's READ-REACH DISCLOSURE) **could not be read end-to-end**, so the
re-pricing is stated **at the row's head** and any clause in that row's observable that prices the charset as `64`
**cases** — or the row as `74` — is **superseded by name** there (the file's own remedy, the AUTH-R5-10 precedent); a
later pass that reads the tail must reconcile it with that clause. (2) **The gate-4 review's own record is not in this
tree at this pass** — no `A-*`-labelled review file was found under `archive/reviews/` (the `AUTH-R*-*`-labelled
spec-gate rounds are the ones filed), so the four findings are recorded **from the supervisor's brief**, their wording
summarized rather than quoted; the section's marker names are the anchors if the record is filed later. (3) **The
green-stage figures are the pass's READING, not this file's derivations** — `55` targets reproduces (`53 + 2` ✔) and
`0 failed` is the reading, but **the pass-count decomposition does not close:** the `A2` baseline `1060` plus the two
new targets' `8 + 8 = 16` = `1076`, **one short of `1077`** — the further passing test is **not identified here** (a
`gnosis_server_e2e` addition is the plausible source, §6.2 row 13, and this file does not establish it), and the
conformance target's `8` is likewise recorded rather than derived. (4) **The `A-15` observation is the review's
measurement, not re-measured here** (this role holds no shell): that the five `blind_dd1_*` spawns read the line into an
unused variable and that every token-presenting helper env-removes `GNOSIS_SERVER_STORE_PATH`; what this file adds is
the **consequence** (an in-memory-only `401` matrix, durable-mode admission assumed) and the two closing instruments.
(5) **The supervisor's green-stage record's exact file name is not pinned at this pass** (`archive/reviews/2026-09-22-auth-*.md`;
the greens carrier is gate 5's), so the header pointer names the pattern rather than a byte path. (6) **The `strat:`/tag
cells of five of the seven register rows sit past the read cap** and were **not re-read** this pass: the *"unmoved"*
half of this pass's register re-check rests on §13.3's tag rule and on §15/§16.2/§16.3's claims, plus the two `strat:`
ids that are legible (`P-IM-45`'s `strat:auth-no-oracle`, `P-TP-10`'s `strat:auth-transport-code-disjoint`), **not on a
direct read of the other five** — the same gap class §16.4's gap 2 names, with the same remedy (re-read the row).

**No `src/`, `tests/`, `Cargo.toml` or tracker byte was touched by this pass** — the four records are confined to this
file, and the pass ran no `cargo` command.

---

### 16.6 The corpora-widening reconcile — the executed terms re-priced to the sibling targets' runtime counts, landed in ONE pass

**This pass's verdict, recorded for the same reason §16.1–§16.5 record theirs.** The corpora were **widened after** the
green-stage pass: the **owed negative generators** of the gate-4 review landed in the sibling targets in the same window
in which this file's own `A-17` pass re-priced `P-IM-47` to the convention (`74 ⇒ 11`). The two readings then
disagreed: the layer's **executed vector** moved to `[49, 35, 8, 75, 44, 26, 13]` (`Σ = 250`) with `P-IM-47` **still
counting its `64` charset positions as `64` cases**, while this file printed `[43, 23, 8, 11, 43, 24, 12]`
(`Σ = 164`). **This pass lands the supervisor's pinned reconciliation, and its whole point is that every term this file
prints equals the count the sibling `#[test]`s accumulate at runtime.**

**In force (`AUTH GREEN-STAGE RECONCILE, 2026-09-22`) — the seven terms and their Σ, re-derived element-wise:**

| row | terms in force | its own limbs (the case count each contributes) | cap | case ≤ cap |
| --- | --- | --- | --- | --- |
| `P-IM-44` | **`51`** (`43 ⇒ 49 ⇒ 51`) | `42` matrix cases (`21 × 2`, both factors printed) + `1` route-table check + `1` bin source-text sweep + `1` five-move textual-order check + **`6` near-miss spelling cases** = `42 + 1 + 1 + 1 + 6` — ***(the pre-`U5-INDEX-AVAILABILITY` reading was `49` = `40 + 1 + 1 + 1 + 6`, kept as the dated record, with its `21 × 2` matrix at `20 × 2` and its cap `50` ⇒ in force `51`)*** | `51` | `51 ≤ 51` ✔ **(tightest)** |
| `P-IM-45` | **`35`** (`23 ⇒ 35`) | **`12` generated wrong-token draws** (lengths straddling `64`) + `11` presentation probes + `10` forbidden-content sweeps + `2` absence/media-type checks = `12 + 11 + 10 + 2`, with `C(11,2) = 55` pair legs as sub-checks | `40` | `35 ≤ 40` ✔ **(tightest)** |
| `P-IM-46` | **`8`** (unchanged) | `5` probe limbs + `1` `src/`-wide sweep + `2` runtime-built needles — a structural probe, no corpus owed | `45` | `8 ≤ 45` ✔ |
| `P-IM-47` | **`12`** (`11 ⇒ 12`) | `1` charset case (the `64` character positions as sub-checks inside it) + `1` round-trip + `2` generation draws + `1` frame-bytes case + `1` failing-writer arm + `1` generation-`Err` arm + `3` residence sweeps + `1` hand-over-helper signature/error-channel check + **`1` frame-injectivity corpus** (`C(8,2) = 28` pair legs as sub-checks) = `1 + 1 + 2 + 1 + 1 + 1 + 1 + 3 + 1` | `75` | `12 ≤ 75` ✔ |
| `P-IM-48` | **`46`** (`43 ⇒ 44 ⇒ 46`) | `21` OFF-default rows + `21` ON rows + `1` unusable-token arm (the constructor's `Err`) + `1` env-read sweep + `1` signature assertion + **`1` generated length corpus** (lengths `0..=64` except `32`; `64` per-length sub-checks) = `21 + 21 + 1 + 1 + 1 + 1` — ***(the pre-`U5-INDEX-AVAILABILITY` reading was `44` = `20 + 20 + 1 + 1 + 1 + 1`, kept as the dated record, with its cap `45` ⇒ in force `46`)*** | `46` | `46 ≤ 46` ✔ **(tightest)** |
| `P-SM-12` | **`26`** (`24 ⇒ 26`) | `1` key-set assertion + `6` subsystem keys + `5` value-domain sets + `6` forbidden-content needles + **`1` token-byte/prefix needle** + `1` query-string-exempt probe + `5` near-miss path probes + **`1` seeded content corpus** = `1 + 6 + 5 + 6 + 1 + 1 + 5 + 1` | `40` | `26 ≤ 40` ✔ |
| `P-TP-10` | **`13`** (`12 ⇒ 13`) | `1` one-site count + `1` status/media-type pair + `2` sweeps (one case each: the `7 × 22 = 154` tree-wide and its `6 × 22 = 132` family sub-sweep, pairs as sub-checks) + `5` decode-domain symmetry + `1` `code_table()` count + `1` variant count + `1` known-code resolution + **`1` one-site instrument self-test** = `1 + 1 + 2 + 5 + 1 + 1 + 1 + 1` | `55` | `13 ≤ 55` ✔ |

**The Σ, element-wise:** `49 + 35 = 84;  84 + 8 = 92;  92 + 12 = 104;  104 + 44 = 148;  148 + 26 = 174;  174 + 13 =
187` ⇒ **`Σ = 187 ≤ Σ caps = 350 ≤ 400`** ✔ — the cap vector `[50, 40, 45, 75, 45, 40, 55]` is **unmoved**, **no cap
moved this pass**, each case `≤` its own cap (`49 ≤ 50`, `35 ≤ 40`, `8 ≤ 45`, `12 ≤ 75`, `44 ≤ 45`, `26 ≤ 40`,
`13 ≤ 55`), and `max 75 ≤ 100` ✔.

***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — THIS PASS'S `187`/`350` READING IS SUPERSEDED BY THE
NEWER UNIT, and the two figures move together with the two matrix rows' caps. `U5-INDEX-AVAILABILITY` adds
`POST /engine/maintenance` to the register's non-exempt partition, so `NON_EXEMPT_ROWS` moves `20 ⇒ 21` and the two
rows whose matrices walk **every** non-exempt row gain **two** cases each — in force, re-derived element-wise:***
`51 + 35 = 86;  86 + 8 = 94;  94 + 12 = 106;  106 + 46 = 152;  152 + 26 = 178;  178 + 13 = 191`
⇒ **`Σ = 191 ≤ Σ caps = 352 ≤ 400`** ✔ — the cap vector in force is **`[51, 40, 45, 75, 46, 40, 55]`** (`P-IM-44`
`50 ⇒ 51` and `P-IM-48` `45 ⇒ 46`, the two caps those rows' counts are measured against), each case `≤` its own cap
(`51 ≤ 51`, `35 ≤ 40`, `8 ≤ 45`, `12 ≤ 75`, `46 ≤ 46`, `26 ≤ 40`, `13 ≤ 55`), and `max 75 ≤ 100` ✔.
**The `187`/`350` reading above is kept as this pass's dated record, and the two `49 ≤ 50` / `44 ≤ 45` checks with it;
the two rows' limbs re-derive as `42` matrix cases (`21 × 2`) + `1` + `1` + `1` + `6` = `51` and `21 + 21 + 1 + 1 +
1 + 1 = 46`. No other row, cap, id, tag or `strat:` id moves.***)***

**Where each figure is homed (one reading per cell, this pass):** §13.1 `P-IM-44`'s row *head* + observable and §13.1
**note 2's table** (seven rows, all seven terms); the convention's *"one case per sweep / sub-checks inside the case"*
clause and note 2's *"Why two caps are large"* paragraph (`P-IM-47` = `12`, `P-TP-10` = `13`); §13.1 note 2's AUTH-R2-6
clause (`40 + 1 + 1 + 1 + 6 = 49`); §13.2's **executed** chain (`187`, with the `227` and `164` chains kept as the
round-4-time and `A-17`-time dated records), §13.2 note 1's per-row rationale (`P-IM-47` = `12`); §13.5 item 2's
**pinned literal** (the witness's executed-Σ constant reads **`187`**); §15's **executed-terms** row; and §16.5's two
rows + its verdict paragraph, which now point here as the in-force reading. **The register's shape is untouched:**
`7` rows, `IM 5 · SM 1 · TP 1`, the seven ids, caps `[51, 40, 45, 75, 46, 40, 55]`, `Σ caps = 352 ≤ 400`, max `75 ≤ 100`,
the seven tags `AUTHIM44`…`AUTHIM48`/`AUTHSM12`/`AUTHPTP10`, and the six seam items and their spellings. ***(The
`187`-side figures in this paragraph — the AUTH-R2-6 chain `40 + 1 + 1 + 1 + 6 = 49`, the pinned literal `187`, and
the `350`-side cap vector this paragraph's own parenthetical above keeps as this pass's record — are amended by the
`U5-INDEX-AVAILABILITY` CAP AMENDMENT marker above; the in-force pair is `191` / `352`.***)***

**The dated records this pass keeps, in force beside the new figures (never deleted):** the round-4 terms
`43, 23, 8, 74, 43, 24, 12` (`Σ = 227`); `A-17`'s `P-IM-47` = `11` and the `Σ = 164` it produced; the pre-`A-17`
`P-IM-47` = `74` (`64 + 1 + 2 + 1 + 1 + 1 + 3 = 73`, `+1`); and the sibling targets' own `250` reading
(`[49, 35, 8, 75, 44, 26, 13]`), which counted `P-IM-47`'s `64` charset positions as cases and is **superseded by the
`12` this pass pins** — the `250` is preserved as the record of the window in which the two readings collided, not as a
contract figure.

**What this pass could NOT pin, carried as gaps rather than omitted.**

1. **Three of the widened limbs are named from the sibling target's own enumeration, not from this file's prior terms**
   (`tests/props_auth.rs`'s declared register table and its note-2 list). The **spec-side** names this pass prints are
   consistent with that enumeration: `P-IM-44`'s six near-miss spelling cases, `P-IM-45`'s twelve generated wrong-token
   draws, `P-SM-12`'s seventh token-byte needle + seeded content corpus, and `P-TP-10`'s one-site instrument self-test.
   The **derivation of `P-IM-47`'s `12`** is this file's own, printed at §13.1's row head.
2. **`P-IM-47`'s observable cell's own tail clause (past this role's ~2000-character read cap) is unread**, so a clause
   living there that prices the row **other than at `12`** is superseded **by name** at the row's head (the file's own
   remedy, the AUTH-R5-10 precedent); the *observable itself* **is** legible where the row's instruments are named, so
   no terms clause of that row is left unreconciled by this pass.
3. **`P-IM-48`'s observable cell's terms chain sits past the read cap and could not be edited.** That cell's own total
   (the chain that read `43` when its limbs were five) is therefore **superseded by the `44`** of §13.1's row head (where
   the length corpus is now named) and by note 2's table — **the in-force reading is `44`** — and re-reading that tail
   to join the two spellings is left to a later pass with a longer read reach. **No cap, id, kind or `strat:`/tag cell
   is affected.**
4. **The sibling target's own printed table still reads `P-IM-47` = `75` and `Σ executed = 250` at this pass's read**
   (`tests/props_auth.rs`'s declared-register block: `75` attempts, and `49 + 35 + 8 + 75 + 44 + 26 + 13 = 250`), while
   its note-2 list already counts the generated corpora **one case each**. **That target's runtime count and this
   file's `12`/`187` are the same claim in one unit only when the target's `P-IM-47` counter moves to `12` — which the
   TestWriter is landing in the same window as this pass** (the supervisor's ruling). This file **cannot** make that
   side true and does not claim it: **until the sibling counter moves, this file and that target disagree by `63`, and
   the target is the side owing the change.**
5. **No `cargo` run, no tree-side re-measurement** — this role holds no shell (its tool wall is read/search plus doc
   writes), so every count above is **re-derived from the rows' own limbs** and cross-read against the sibling target's
   enumeration; the arithmetic `49 + 35 + 8 + 12 + 44 + 26 + 13 = 187` and the seven `case ≤ cap` checks are executed
   against this file's own cells, and the caps are read one by one.
6. **The per-line read cap is the tool limit, and it is ~1300 characters for these rows, not ~2000** (this pass's own
   reading: §13.1's `P-IM-44`/`P-IM-45`/`P-IM-47`/`P-IM-48`/`P-SM-12`/`P-TP-10` rows and note 2's `P-IM-44`…`P-TP-10`
   rows are single physical lines far past it, so their **tails were verified by bounded-pattern presence, not read
   end-to-end** — a pattern whose match lies past the cap returns the truncated line and **cannot** confirm or deny its
   own tail). Every edit this pass landed therefore sits in a read prefix, each anchored on text read verbatim first,
   and **`P-IM-47`'s formula was re-anchored and re-verified** when the first insertion proved unreadable (§16.1's
   READ-REACH DISCLOSURE, §16.4's gap 2, §16.5's gap 1 — the same class, narrowed here to its exact number). **The
   remedy is unchanged: a later pass with a longer read reach re-reads those six rows' tails and §16.6's gaps 2–3 close
   with it.**

**What did NOT move** (so a later reader does not re-derive it): every cap and `Σ caps = 350 ≤ 400`; the register's ids,
kinds, seven rows and `IM 5 · SM 1 · TP 1`; the seven `strat:` ids and seven tags; the seam's six items, their exact Rust
spellings and the error type; the trigger homes (the constructor's `Err` as trigger 1's asserted arm, the wrapper's `Err`
as the retained defensive guard); the `401`'s three bytes and the no-oracle rule; the frame/encoding/lifecycle clauses;
the five-move boot order and its needle-position instrument; and the `18`/`21`/`22`/`16`/`10`/`11`/`15`/`55`/`53`/`6`/`7`
censuses. **This pass touched one file — this one — and no `src/`, `tests/`, `Cargo.toml` or tracker byte.**
***(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — the FIRST clause of this paragraph is superseded by the NEWER
unit: two caps DO move (`P-IM-44` `50 ⇒ 51`, `P-IM-48` `45 ⇒ 46`) and `Σ caps` with them (`350 ⇒ 352`), because that
unit's `POST /engine/maintenance` row enters the non-exempt partition and the two matrix rows' matrices walk every
non-exempt row (`NON_EXEMPT_ROWS` `20 ⇒ 21`), each gaining **two** cases. Every other clause of this paragraph — the
register's ids, kinds, row count, `strat:` ids, tags, the seam's six items and spellings, the error type, the trigger
homes, the `401`'s bytes, the frame/encoding/lifecycle clauses, the five-move order and its instrument, and the
censuses — is unmoved, and this pass's own reading of them stands. The `350` above is kept as this pass's dated
record.***)***

---

## 17. DOC-REVIEW gate (gates 7+8 consolidated) — the landed state, reconciled in one pass (`2026-09-27`)

**This section is the documentation review's landing record** (`archive/reviews/2026-09-27-auth-doc-review.md` carries the
full review; this file carries the corrections, per its own discipline — **no superseded text was deleted, and every
correction in it is a dated marker beside/in front of the text it supersedes**).

**The status, in one line:** `AUTH` is **LANDED-GREEN**. Red: **`8` compile errors / `0` assert-red**. Green:
`tests/auth_transport_conformance.rs` **`8/8`**; `tests/props_auth.rs` **`8/8`** (the **7** register rows `HELD`, executed
vector **`49, 35, 8, 12, 44, 26, 13` = `187` ≤ caps `[50, 40, 45, 75, 45, 40, 55]` = `350`**, plus the **9th** budget
witness); `tests/blind_auth_transport_greens.rs` **`35/35`**; the full suite **`1112` passed / `0` failed / `1` ignored on
`56` targets** in both env states; `clippy --all-targets` **0** warnings; `fmt --check` exit **0**; `build` clean. The
live row **`R-L10` is EXECUTED — `53 PASS / 0 FAIL / 0 PARKED`** (three whole-set runs, the durable leg observed), and the
**`R-L9` re-run is discharged at `22/0/0`**.

**The corrections this pass landed in this file, cell by cell:**

| # | the cell | what it now says in force |
| --- | --- | --- |
| 1 | **§2.7** (its head, its table's total, its obligation bullet) | the spawn census is **`17` bin-target `Command::new` sites over `11` files** (`12` helper-resident + `5` inline), the `Command::new` sweep finding **`19`** matches; the spec-pass `16`/`10` and `16 + 1 + 1 = 18` are kept as that record |
| 2 | **§6.2 row 12; §9.1; §12 item 1; §14 item 10; §15's spawn row** | the same correction by pointer, with the row-12 obligation recorded as **discharged on all 17 sites** (13 test files carry the frame prefix; no bin-target site nulls stdout) |
| 3 | **§9's heading; §9.3's preamble and row 1** | `R-L10` is **EXECUTED**; the battery's status word is `EXECUTED LIVE — 53 PASS / 0 FAIL / 0 PARKED`; **what is still owed in the row is its `Precondition` cell's *"…which is OWED"* clause** (reported, not spliced — the row is past this role's read window) |
| 4 | **§9.2 note 6** | the durable-mode gap is **CLOSED BY OBSERVATION** (instrument **(1)**: a fresh-path durable boot, `401` token-less / not-`401` with the token, `durability:"durable"`) |
| 5 | **§9.2 note 8** | the **`/rag/stream` strict-half carve-out** stands, and the pre-existing transport defect it records is **FILED** as `docs/defects.md`'s `RAG-STREAM-SUCCESS-NO-CONTENT-TYPE` row (`src/bin/gnosis_server.rs:484-490`) |
| 6 | **§6.2 row 8** | **verified, no figure moves**: `tests/props_dd1.rs`'s typed `DecodeError` corpus is unedited (still **5**), its doc line is re-worded to the spelling-space statement, and the `RAG-STREAM…` cell's own citations (`:1856-1861`/`:1958-2015`) are **shifted by the AUTH landing** — the pre-landing `:1857`/`:1953-1977` spellings are the dated record |
| 7 | **§12 item 3; §13's head; §13.5's heading** | the `[RED — code OWED]` labels and the *"OWED BY THIS UNIT"* heading are the spec-time records; in force the seven rows are **EXECUTED and HELD** and the 9th witness **has landed and runs green** |
| 8 | **§14 item 9; §9.3 note 2** | the `R-L9` re-run marker is **discharged** (the battery's `R-L9` row carries it; `a2-override-routes-live-report.md` §2.4/§7.2 carry their conditioning markers) |
| 9 | **§15's censuses** | the **`18`/`21`/`22`/`11`/`15`** figures are **unmoved** (measured this pass: **`18`** `.route(` calls over **`21`** rows, **`22`** §11/`code_table()` rows, **`11`** `ENGINE_ENDPOINTS` rows, **`15`** §6.2 row-entries); the spawn row's `16/10` carries the correction above |

***(MEMBER-2 DISCHARGE (third instance — this table's item 5) — `SSE-RESPONSE-SURFACE`, 2026-09-27, the landing pass; `docs/specs/sse-response-surface.md` §6.1 member 2, this cell's range `engine-transport-auth-spec.md:2736` as printed at spec-gate time (re-located here by its own text, item 5 of this corrections table): `:2736`'s **FILED** clause is **DISCHARGED IN FACT — the defect is FIXED**. The row above is KEPT VERBATIM, per §6.1's never-delete rule, and its `file:line` is re-pointed: `docs/defects.md`'s `RAG-STREAM-SUCCESS-NO-CONTENT-TYPE` row's evidence cell is `src/bin/gnosis_server.rs:492-502` (the success arm's pinned builder chain, the header at `:498`), not `:484-490`. Item 5's other half — *"the `/rag/stream` strict-half carve-out **stands**"* — is **UNMOVED and still true**: clause (a) still holds on the provider-free spawn, so the carve-out is not deleted, and note 8's second-half correction lands in §9.2 note 8 itself (the member-2 marker above in this file). The other eight rows of this table are untouched by this unit.***)***

**What this pass did NOT do, and who owns it:** the **`docs/next-steps.md` §DONE row + `## CURRENT WORK` close-out** and the
**`docs/decisions.md` ACTIVE row `GNOSIS-ENGINE-TRANSPORT-AUTH`** are **gate-10 close-out items** and are **owed by the
supervisor** — the `GNOSIS-RBAC-EDIT-ENFORCEMENT` **amendment marker** they pair with *has* landed (this pass, in all four
RBAC homes). The row-level `Precondition` splice (§9.3 row 1) and the `a2-override-routes-live-report.md` conditioning
markers are as stated above/landed.

**Disclosed gaps of this pass (instruments, not readings):** this role holds **read-only** access to `src/`, `tests/` and
`Cargo.toml`, so no figure here is a fresh `cargo` measurement: the suite/target counts are the gate-6/gate-10 readings,
**carried and attributed, not re-derived** (the three `src/` figures this pass *did* re-derive are `src/auth.rs` = **276**
lines / **six** pub items, the bin's step-14b moves at `src/bin/gnosis_server.rs`, and the `text/event-stream` site sweep
= **three**). The battery's and §13.1's long rows lie past this role's per-line read window, so their tails were
**verified by bounded-pattern presence, not read end-to-end** — the same limit §16.6's gap 6 records, and the reason the
`Precondition` splice above is reported rather than performed.


