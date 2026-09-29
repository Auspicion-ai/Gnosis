# D-D2 blind-greens — the retention trim and the numeric bound (gate 5)

| field | value |
| --- | --- |
| **unit** | **D-D2** — the retention trim and the numeric bound (gap **`G-2`**), `docs/specs/durable-store-spec.md` **§2.15.A** |
| **gate** | **5 — blind-greens** (Blind-test writer), run after the unit's greens and after the adversarial gate's landing |
| **executable artifact** | `tests/blind_dd2_retention_trim_greens.rs` — **1408 lines**, **16 scenarios** (one per `#[tokio::test]`) |
| **this report** | `docs/specs/dd2-retention-trim-greens.md` |
| **verdict** | **GREEN — 16 / 16 GREEN, 0 RED, 0 scenario-NOT-VERIFIED that the contract makes reachable**; the NOT-VERIFIED set is the contract's own unobservable residue, enumerated in §6 |
| **suite total after this set** | `cargo test --no-fail-fast -- --test-threads=1` ⇒ **954 passed / 0 failed / 1 ignored**, exit 0 — i.e. the **934/0/1** pre-set baseline **+ my 16** **+ 4** from `tests/dd2_gate4_host_findings.rs`, a D-D2 gate-4 layer **authored concurrently by another agent during this pass** (see §5.3) |
| **`fmt` / `clippy`** | my two files: `rustfmt --check --edition 2021 tests/blind_dd2_retention_trim_greens.rs` **exit 0** (`cargo fmt --check` is a workspace-wide instrument: it does not scope to one path); `cargo clippy --test blind_dd2_retention_trim_greens` **0 warnings**. Tree-wide, measured while other agents were still editing the same checkout: `fmt --check` red on files **not mine** (observed in sequence: `tests/zz_h1_probe.rs`, `tests/dd2_gate4_host_findings.rs`, `tests/props_dd1.rs`); `clippy --all-targets` **1 warning**, in **`src/store/durable.rs:1148`** (`clippy::question_mark`) — **not mine** and not edited (I own no `src/` file and no other test file) |
| **RED findings** | **none** — no scenario falsified a contract cell |

## 0. The blind rule, and how the two undocumented spellings were resolved

**No `src/` file was read** to produce either artifact, and **D-D2's own test layers were not
read** (`tests/dd2_retention_trim_conformance.rs`, `tests/props_dd1.rs`) — this set is therefore
**not a self-verification** of them. Every expectation below is derived from the documentation's
own cells (§3). Where a documented *path* did not resolve, it was resolved by **compilation and
the generated item list**, never by opening a source file:

- **§3's naming discipline** (*"the identifiers below are shapes, not a mandate on spelling"*)
  makes the two test-only seams' **spellings the Implementer's** while pinning their **class,
  scope and semantics**. A.3 pins the classes: **`Store::trim_bound_advance`-class** (O-8, the
  per-store bound supplier), **`Store::trim_write_fail_advance`-class** (O-10, the one-shot
  trim-write failure supplier). The landed spellings were resolved against the **compiled
  crate's generated item list** (both are `#[doc(hidden)]`, so rustdoc's rendered item list
  omits them — the hidden-item names were read from the crate's compiled metadata, and the
  signatures were then **confirmed by compilation**); the public surface used
  (`open_store`, `StoreConfig::durable`/`with_provider_identity`, `retention_floor`,
  `journal_len`, `epoch`, `committed_seq`, `change_cursor`, `journal_entries_after`,
  `cursor_retention`, `classify_cursor`, `CursorRetention`, `durability`, `durable_write_path`,
  `snapshot`, `compose_boot_indexes`, `load_derived_artifacts`, `DerivedLoadOutcome`,
  `DerivedMismatch`, `route_bijection`, `server_status`, `code_table`, `from_wire`) was read
  from the **generated rustdoc item list**.
- **Disclosed reach limit:** the bound constant `DURABLE_JOURNAL_RETENTION_MAX_ENTRIES` is
  **`pub(crate)`**, so a test target cannot name it; the set restates `256` as **A.1 pin 2's
  default instance** (the value is *behaviourally* verified by the 257-commit default instance,
  `g01`) and, in every seam-driven scenario, asserts against **`TRIM_MAX` — the bound in force**
  (A.2's `(b)`), never against the literal.
- Hermeticity (§6.5 / §8A.2 C-4): every durable path is a **temp directory**, every store is
  built from an **explicit `StoreConfig`**, and the file is identical with and without
  `GNOSIS_SERVER_STORE_PATH` / `GNOSIS_SERVER_OLLAMA_URL` / `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS`
  (run C below). The one scenario that touches the environment (`g11`) restores every variable
  it sets and asserts that the trim is **not** driven by it.

## 1. Sources, with the cells the expectations come from

**Primary (all read):** `docs/specs/durable-store-spec.md` —

- **§2.15 clause 1** (the journal is retained; the floor is *"the boundary of that window … the
  highest `seq` the store has discarded"*) · **clause 1a pins 1–5** (never trimmed in memory and
  `epoch() == journal_len()` **always** on an in-memory store; `journal_len() == head − floor`
  and `epoch() == head`; `floor == 0` iff nothing trimmed; the recovery-time filter `seq > floor`
  with the floor **re-derived** as `max(restored_floor, head.saturating_sub(256))`; the floor
  persisted and a **high-water mark never lowered**; the validation key reads `epoch()`; the
  token equals `journal_len()` **only when `floor == 0`**) · **clause 2** (retention is bounded;
  a trim may discard only log the checkpoint covers) · **clause 3** (the governing predicate
  **`cursor <= floor` ⇒ REFUSED**, exactly one carve-out **`"0"` when `floor == 0` is ANSWERED**;
  rendering **(i)** — an explicit resync-required outcome; the uninterpretable/foreign class is
  **not** this refusal) · **clause 4** (the amended semantics table; a repeated `seq` is a
  **REPEAT, never a gap**).
- **§2.15.A A.1** pins 1–6 (the constant's shape; **`256`**; the target `max(0, head − 256)`;
  **a maximum, never a target**; the value's justification; **the closed read set stays FIVE —
  no sixth read, no new env var**) · **A.2** (*when it runs* (i)–(iv); the **target formula**;
  the **placement** `(a)` — after the head is published, while the commit's journal guard is
  held, its `head` the just-published `seq` **not** a pre-commit `epoch()` read; the bound term
  **`TRIM_MAX`** `(b)`; **the store artifact only** `(c)`; what it may discard; the
  must-not-break clauses 1–7 incl. the failed-commit rule and **clause 4A**; the invariants
  **I1–I6**) · **A.3** the observables **O-1…O-10** (incl. the **three** seam classes and the
  one-shot/per-store rules) · **A.4** items 1–9 · **A.5** residuals 1–4 · **A.6** the negative
  half.
- **§2.4.1** (the commit discipline, the durable edge last) · **§2.4.2** (the absolute
  failed-commit state rule) · **§2.5** (`open` = recover-or-refuse) · **§2.9 / §8A.2**
  (C-1…C-4 — the closed five-form read set and hermeticity) · **§2.11** (the three-valued
  `durability`) · **§3.1** (`StoreConfig`/`StoreMode`, `durability`, `durable_write_path`,
  `committed_seq`, `retention_floor`, `open_store`) · **§3.2** (`epoch`/`journal_len`,
  `append_journal`'s pinned shape) · **§3.3** (**V-2**, **V-8**, **V-10**, **V-11**, **V-12**) ·
  **§3.4** (**F-3/F-4/F-6/F-11**) · **§5.1 items 16/17** (the negative probe; the D-D2 test-side
  cells) · **§5.3** and its D-D2 un-park marker · **§5.4.A items 1–8** (the same-unit set) ·
  **§6.2** (`P-IM-20`, `P-IM-21`, `P-IM-23`, `P-SM-9` and the D-D2 register row) · **§6.3**'s
  `P-IM-21`/`P-SM-9` notes (shapes **(a) bound boundaries / (b) the no-loss rule / (c) the
  rewind-never-lowers case** + the negative shape) · **§6.4 item 8** (the ratified read-only-dir
  injection route) · **§6.5** (hermeticity) · **§8A.4 `G-2`** (the closure marker), **`G-4`**
  (no file-name/layout witness), **`G-7`** (the power-cut residual).
- `docs/specs/p2-gnosis-server-live-pending-battery.md` **§3.6** (`R-L5`, `R-L6`, and the
  **`R-L7`** row with its D-D2 un-park markers and its honest boundary) and **§4**'s note.
- The landed greens set used for **seam spellings and shapes only** (never for expectations not
  in the contract): `docs/specs/dd1-durable-store-greens.md`,
  `docs/specs/u4-cursor-paged-reads-greens.md` (§2.1's floor-seam and `classify_cursor` shapes).

**Not read (the blind rule):** all `src/` files; D-D2's own test layers.

## 2. What the set does *not* claim

- **No live criterion is asserted in-process.** `R-L7` (ii) — and `R-L5`/`R-L6` — are **live
  rows**; their executable half is **gate 6's**. This set asserts the **lib-observable**
  consequences the contract pins (the floor advanced by the **production** trim, the refusal
  classification, the persisted floor), and never a wire status, a spawned process, or a
  `journal_len() == 256` (the row's own honest boundary).
- **No file, no name, no byte layout, no mtime** is asserted anywhere (`G-4`, A.5 residual 3(iii)).
- The 8-row register / PBT layer is **not** claimed here (that is the PBT gate's and the
  adversarial auditor's), so this report restates no cap or register verdict.

## 3. Scenario table

`GREEN` = observed exactly as the cell pins. `NOT-VERIFIED` = the contract makes the cell
unobservable at this layer for a stated reason.

| id | the doc cell | expected | observed | verdict |
| --- | --- | --- | --- | --- |
| **g01** `default_bound_is_a_ceiling_and_the_trim_uses_the_just_published_head` | A.1 pins 2/3/4 · A.2 placement `(a)` · I1–I5 · O-1 · §6.3 shape (a) | 256 commits ⇒ `epoch()==256`, **no trim at the bound** (`floor==0`, `journal_len()==256`); the **257th** ⇒ `epoch()==257`, `floor==max(0,257−256)==1` (**the just-published head**, never a pre-commit read), `journal_len()==256`, `journal_len()<=256`, `journal_len()==epoch−floor`, contiguous `(floor, head]`, `epoch() > journal_len()` on the trimmed store; a second over-bound commit keeps the cap and never lowers the floor | all four equalities/inequalities held at both instants; contiguity `2..=257`; floors `0 → 1 → 2` | **GREEN** |
| **g02** `a_deeper_floor_is_conformant_and_the_next_trim_is_a_no_op` | A.1 pin 3's clamp/instance markers · A.1 pin 4 · A.2's target formula · A.2 (iv) · O-7 (2nd half) · O-9 | with `TRIM_MAX=3`: after 4 commits `floor==1`; a seam raise to `3` (deeper than the bound's term) is conformant and still satisfies I2; the next commit's target `max(3, 4−3)=3` is **not greater** than the floor ⇒ **no-op**: floor and journal unmoved except the appended entry | `floor 1 → 3`; next commit left `floor==3`, `journal_len 1 → 2` | **GREEN** |
| **g03** `an_under_bound_commit_runs_no_trim_and_moves_nothing` | A.2 (iii)/(iv) · O-7 (1st half) · V-11 | an under-bound commit moves neither the floor nor the journal beyond its own entry; `floor==0` on a never-trimmed store | held (`floor` constant, `journal_len` +1) | **GREEN** |
| **g04** `the_bound_seam_is_per_store_and_the_constant_stays_the_default_for_the_other` | O-8's **scope** pin · A.1 pins 2/6 | two durable stores in one process, the seam called on one: the seamed store trims **at its supplied value** (4 commits ⇒ `floor==1`, `journal_len==3`); the other trims **at the format constant** (⇒ `floor==0`, `journal_len==4`) | exactly as pinned | **GREEN** |
| **g05** `cursor_at_or_under_a_positive_floor_is_refused_and_zero_on_a_zero_floor_is_answered` | §2.15 clause 3 · F-11 · V-11 · O-3 · O-4 · `P-SM-9/b` | on a fresh store `cursor_retention("0")` is **not** `Refused`; after a **production** trim (`floor>0`): a cursor **at** the floor and one **below** it are `Refused`, the same `"0"` token is `Refused`, a cursor strictly inside the window and the head are answered; `classify_cursor` agrees with the store observable at the boundary | all six held; the pure discriminator was `Refused{..}` at `floor` | **GREEN** |
| **g06** `recovery_keeps_only_seq_above_the_floor_and_restores_the_floor` | O-5 · clause 1a pin 2's recovery-time filter (in force) · V-12(ii) · I2 · I6 | after a **non-no-op** trim, the re-opened store's `floor >= f` (restored, **not** recomputed from the journal's length), `epoch()` unchanged, `journal_len()==head−floor`, entries contiguous, and the boundary cursor still `Refused` | held; `floor` restored exactly (the non-rewinding equality instance) | **GREEN** |
| **g07** `a_rewind_never_lowers_the_floor_and_the_window_stays_contiguous` | O-6 · clause 1a pin 3 · I6 · clause 4's REPEAT row | (i) O-6's driver — a floor control set **strictly ahead** (`f > head`, clamped to the head) then a re-open ⇒ `floor(after) >= floor(before)`, `floor <= head`, and the cursor is still the head's decimal rendering; (ii) a **second, non-empty-window** instance (`f = head−1`) ⇒ `floor(after) >= floor(before)`, entries contiguous, a re-presented `seq` above the floor answered and the floor's own value refused | both instances held; `change_cursor()==epoch().to_string()`; no gap | **GREEN** |
| **g08** `a_failed_trim_reports_the_commit_landed_with_the_floor_unmoved` | **clause 4A** · O-10 · F-6's round-2 marker · §5.4.A item 1 | with the one-shot injection armed: the commit's own write **succeeds** ⇒ `Ok` (never `PersistenceUnavailable`, never `ConflictError`, no rollback), token `== epoch()`, **floor unmoved**, `journal_len()==epoch−floor` and **legitimately over the bound** (no `<=` assertion), `durability == "disabled"`, window contiguous | all held (`epoch 4`, `floor 0`, `journal_len 4 > 3`, `durability Disabled`) | **GREEN** |
| **g09** `the_trim_failure_injection_is_one_shot_and_the_retry_advances_the_floor` | O-10 (**one-shot**, idempotent arming, item (5)) · clause 4A (b)/(e) | arming twice arms **one** failure; the retry returns `Ok` with a **strictly greater** token, its own production trim reaches the **full** target in **one** commit (⇒ the injection was consumed exactly once), and `durability` is repaired to `"durable"` | held (`floor 0 → 2`, `journal_len 4 → 3`, token 4 → 5, `durability Disabled → Durable`) | **GREEN** |
| **g10** `a_failed_commit_write_is_the_persistence_unavailable_class` | F-6 · §2.4.2 · §2.14 · §6.3's negative shape (c) · §6.4 item 8's ratified route | an over-bound commit whose **own** write fails ⇒ `Err(PersistenceUnavailable)` with `wire_code()`/`server_status` `503 "persistence_unavailable"`; `epoch()`/`journal_len()`/`retention_floor()` **all unchanged** (no trim is reached); `durability == "disabled"`; after restoring writability the retry succeeds and is **not** `ConflictError` and repairs the value | held; the read-only-dir `chmod` route produced the commit-side failure (not the trim's), as the cell distinguishes | **GREEN** |
| **g11** `the_bound_is_not_a_configuration_read_and_ambient_knobs_are_inert` | A.1 pin 6 · §8A.2 C-1/C-3/C-4 · §6.5 · `P-IM-23` | with seven ambient variables set (the four documented forms + three plausible spellings of a **refused sixth** read): `Store::new()` reads `"in-memory"` and has no path; an **explicitly configured** durable store ignores the ambient store knob (and leaves that directory empty); a seam-untouched store does **not** trim at an env-supplied value; the seam-untouched bound is the format constant | held; no file was written to the ambient path; the only store that trimmed at a small bound was the **seam-supplied** one | **GREEN** |
| **g12** `the_negative_half_no_new_row_code_route_or_variant` | A.4 items 2/3/4 · A.6 · §2.11 · `G-9`'s landed marker | `code_table()` is **22** rows with exactly one `persistence_unavailable`; **no** `resync_required` row and `from_wire("resync_required", _) == None`; `route_bijection()` is **17**; `PersistenceUnavailable` ⇒ `503 "persistence_unavailable"`; `HealthReport`'s top-level key set is **7** (six pinned + `durability`) and `subsystems` stays **six bools** | held, all five | **GREEN** |
| **g13** `a_trim_discards_only_covered_log_and_no_authoritative_state` | A.2's *what it may discard* · I3 · `P-IM-20`'s floor clause · §6.3 shape (b), state half | a trimmed store restores **element-wise** the state it held before the restart (revision/state/title/tags/author/timestamps), the deleted document restores as absence, the document and wiki sets are unchanged, `epoch()` matches, the newest entry is **never** discarded, and the trimmed store retains **strictly fewer** entries than a `floor == 0` control at the same head | held (own-vs-own comparison, per `P-IM-20`'s formula) | **GREEN** |
| **g14** `the_persisted_derived_cache_still_takes_the_loaded_path_after_a_trim` | §6.3 shape (b), derived half · clause 1a pin 4 · A.2 `(c)` | a pair of stores at the **same `epoch()`** whose floors differ (the trimmed one `floor>0`), each with a persisted derived cache ⇒ **both** take `Loaded`, i.e. neither `retention_floor()` nor `journal_len()` is a key term; and a **moved key term** (provider/model) still forces `Rebuilt{M-3}`, so `Loaded` is a live decision | held exactly (`Loaded` / `Loaded` / `Rebuilt{class: M3}`) | **GREEN** |
| **g15** `no_read_path_and_no_boot_trims_and_reads_move_nothing` | A.2 (ii) · `P-SM-9/a` read purity · §2.5 · O-5's precondition | (a) a store inside the bound re-opens with its floor, head and retained length **unchanged** (`open` recovers, it does not compact); (b) on the one instance where the window is legitimately **over** the bound (the failed trim), eight rounds of status/cursor/entry/snapshot reads move **no** floor, length, counter, snapshot `Arc` or `durability` value | held, both halves | **GREEN** |
| **g16** `an_in_memory_store_is_never_trimmed_and_both_seams_are_inert` | §2.15 clause 1a **pin 1** · O-9's in-memory instance · O-10's inertness | `Store::new()`: `floor==0`, no durable path, `epoch()==journal_len()` **always** — even with a small supplied bound and with the failure injection armed; the floor seam raises the floor but removes **no** entry; a seam-raised floor is still the boundary a cursor must exceed | held (`epoch==journal_len` at 8/9/10 entries; seam raise to `3` left `journal_len==10`) | **GREEN** |

## 4. Run evidence

All runs `--test-threads=1`, from the repo root, on the landed tree (with the concurrent
`tests/dd2_gate4_host_findings.rs` present):

```
### RUN A
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
### RUN B   (identical — the byte-identical repeat)
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
### RUN C   (GNOSIS_SERVER_OLLAMA_URL / _TIMEOUT_MS / _STORE_PATH set in the ambient environment)
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s
```

**Full suite (after this set):**

```
cargo test --no-fail-fast -- --test-threads=1     ⇒ EXIT=0
PASSED=954  FAILED=0  IGNORED=1
```

**Totals arithmetic, stated so the figure is not mistaken for mine alone:** the pre-set baseline
is **934/0/1**; this set adds **16**; **4** more come from
`tests/dd2_gate4_host_findings.rs` — a D-D2 **gate-4 host-findings** layer **authored
concurrently by another agent during this pass** (it is counted in the suite log as
`tests/dd2_gate4_host_findings.rs test result: ok. 4 passed`). I did not read, write or edit
that file. `934 + 16 + 4 = 954`.

## 5. Disclosures

### 5.1 Corrections I made to my own scenarios (never a weakening to match the engine)

1. **g13, the document-change vehicle.** My first spelling drove the state change through
   `update_document(doc_id, UpdateDocumentRequest { graph: doc.graph.clone(), … })` and the store
   answered
   `ValidationError("graph must be a valid Provident graph (exactly one doc-head and one doc-end)")`.
   The **durability contract pins nothing about the §4.1 document graph's content**, so the
   scenario was **re-expressed through the mutating API the contract does pin** —
   `create_document` → `publish_document` → `delete_document` (a `DocState` change and a removal,
   both authoritative and both appending journal entries). The claim is unchanged; nothing was
   softened.
2. **g13, the comparison's shape.** A **cross-store** element-wise comparison of
   `created_at`/`updated_at` failed on two independently committed stores — a fact about clocks,
   not about trimming. `P-IM-20`'s own formula compares a store against **its own** pre-restart
   state (`"s2's observable state equals the pre-drop state element-wise"`), so the comparison was
   rewritten as **store-against-itself**; the trim-independent terms (revision/state/title/tags/
   author, the sets, `epoch()`) are additionally compared across the trimmed/control pair. No
   cell was weakened; the scenario was made to assert the cell's own form.
3. **g07, my added assertion was wrong against the contract, and was corrected — not the
   scenario's claim.** I first asserted *"a re-presented `seq` above the floor is answered"* in
   O-6's driver, where `f > head` is clamped so the effective floor is **the head**: there
   `cursor == floor == head` must be **REFUSED** (clause 3, the floor is the highest **discarded**
   `seq`). The corrected scenario asserts the refusal in that instance and adds a **second,
   non-empty-window** instance (`f = head − 1`) for the answered shape.
4. **Harness defect (not a doc issue):** a `TempDir` value used as a temporary
   (`open(TempDir::new(..).path())`) was dropped immediately, deleting the directory and making
   the next commit fail with `PersistenceUnavailable`. Bound to a variable; disclosed for
   completeness.

### 5.2 The contract cells this layer cannot reach (NOT-VERIFIED), with the reason

| cell | why NOT-VERIFIED at this layer |
| --- | --- |
| **the LIVE half** — `R-L7` (i)/(ii)/(iii), `R-L5`, `R-L6` | they are **live** rows (a spawned bin, the wire bytes, `kill -9`); the mandate and the battery's own rows put them on **gate 6**. This set asserts their **lib-observable** halves and claims no live criterion ***(DOC-REVIEW gate (D-D2), gate 8, 2026-09-22 — THE LIVE HALF IS NO LONGER UNVERIFIED IN FACT: gate 6 RAN IT and `R-L7` (i)/(ii)/(iii) **PASSED LIVE** against a spawned bin (the floor advanced **by itself** to `26` at `head 282` through 282 CRUD mutations, and the refusal's pinned `400 application/json {"code":"resync_required",…}` bytes were observed **AT** the floor and **below** it), with `R-L5` (16 criteria) and `R-L6` (8 criteria) re-confirmed — **38 verdict rows: 38 PASS / 0 FAIL / 0 row criteria PARKED**, one **sub-observable** parked (the feed-side refusal bytes, structural because the change feed takes no request-side cursor). Carrier: `docs/specs/dd2-durable-store-live-report.md` (§3, §5). This set's own scope claim stands unchanged — it asserted the lib-observable halves and claimed no live criterion, and the live criteria are the battery row's, executed at gate 6.***)*** |
| the refusal's **wire encoding** (`400` + `application/json` + `{"code":"resync_required",…}`, pre-head) | pinned as **U4's** (`G-1`); the lib-level classification is asserted (`g05`) and the *"not a §11 row"* half is asserted (`g12`), but the bytes need the route/boot |
| **A.2 (i)** *"no background task, no timer, no thread, and NO WRITER-ACTOR"* | a source-text/census claim; nothing observable at the lib surface distinguishes a timer that never fires. (Its *effect* — a trim only ever observed on the commit path — **is** asserted: `g15` shows no read and no boot moves the floor) |
| **A.2 (iii)** *"at most ONE trim per commit and at most ONE checkpoint write per trim"*, and **A.2 (c)** *"the trim's write is the store artifact only"* as **file** facts | the docs themselves dispose of the file-form witness: **`G-4`** (*"no consumer and no test may depend on a file name or a byte layout"*) and **O-7's own NOTE 10**, which discloses the *"no write"* half as a **non-independent tautology** (`"no write"` and *"the observables did not move"* are the same assertion). What **is** asserted: the floor reaches its **full** target in **one** commit (`g09`), the no-op case writes nothing observable (`g02`/`g03`), and the derived artifact the trim must not rewrite still loads with an unchanged key (`g14`) |
| *"the trim runs **with the journal guard held**"* (A.2's placement clause, its mechanism half) | the **head** half is asserted (`g01`: the floor reflects the **just-published** `seq`, so the trim ran after publication). That the trim **takes no second journal lock** is only observable as the **absence** of a deadlock/poison — i.e. by the whole set completing and by further commits after a trim succeeding; no in-process probe can distinguish that from a lucky non-contended run. **Weaker observable, stated as such** |
| the **recovery-time filter's firing instance** — a `restore` that actually **discards** re-presented entries at or below the persisted floor | its **effect** is asserted (`g06`/`g07`: `floor(after) >= floor(before)`, `journal_len()==head−floor`, contiguity, `journal_len() <= TRIM_MAX`). Producing the *firing* case requires either artifact bytes crafted past a `floor` the store already re-stamped at write time (**a `G-4`-forbidden layout-dependent witness**) or a rewind that re-presents entries — which the landed vehicle does not expose |
| the trim's own **`fsync`/`rename` durability**, and the real-disk trim failure | **`G-7`** / A.5 residual 1: an in-process test cannot assert either; the injected failure proves the **contract's class split**, never that a real write can fail (`O-10` says exactly this) |
| **A.2 (iii)'s cost bound** (*"at most 2× on an over-bound commit"*) and **A.5 residual 2** | a **count-of-operations** claim with **no latency assertion** by design; no witness is pinned for it and this set makes no measurement claim (so **GR-3**'s trigger is untouched, as §5.4.A item 7 states) |
| the **bin's** five-form read-set closure (`P-TP-6`'s source-text witness) | `g11` asserts the **lib-side effect** (the bound is not a read; ambient knobs are inert); the closure of the bin's read forms is a **source-text** witness owned by another layer, not reachable from a test target without reading `src/` |
| the **default bound's constant value** as a *named* value | `DURABLE_JOURNAL_RETENTION_MAX_ENTRIES` is `pub(crate)`; the value `256` is verified **behaviourally** in `g01` (the 257-commit instance) and asserted as `TRIM_MAX` wherever the seam supplied a bound. A test cannot `use` the constant |

**0 RED.** No scenario falsified any contract cell; every cell a blind derivation can reach was
observed as pinned.

### 5.3 Workspace observations (not my artifacts, not my edits)

Two concurrent-edit events landed inside this pass, both from other agents working in the same
checkout. Neither was caused by me, and I edited neither file:

- mid-pass, `cargo test` failed to **compile the lib** (`src/store/durable.rs:1040`: *"no method
  named `journal_over_window`"*) — the file's mtime moved within the same second as the failing
  run. It compiled again on the next attempt and the suite then passed; if the suite total is
  re-measured, re-run it against a quiesced tree.
- `tests/dd2_gate4_host_findings.rs` appeared and, briefly, failed to compile under
  `cargo clippy --all-targets` (`no method named `set_commit_seam``); it now builds and its
  **4** tests pass (counted in the 954 total above). It is a **gate-4 host-findings** layer, i.e.
  a **third** D-D2 test layer; I did not read it (the blind rule) and it is **not** part of this
  set.
- `cargo fmt --check` tree-wide was red, at each measurement, on files owned by **concurrently
  working agents — never on mine**: observed in sequence `tests/zz_h1_probe.rs` (an in-flight
  scratch probe), `tests/dd2_gate4_host_findings.rs`, and later `tests/props_dd1.rs`. **My two
  files are `fmt`-clean** (`rustfmt --check --edition 2021
  tests/blind_dd2_retention_trim_greens.rs` ⇒ exit 0; `cargo fmt --check` is workspace-wide
  and does not scope to a path), and `cargo clippy --all-targets` reports exactly **one** warning —
  `clippy::question_mark` in **`src/store/durable.rs:1148`** — which is likewise not mine. A
  tree-wide `fmt --check`/`clippy` verdict must therefore be re-measured after those writers
  quiesce.

## 6. Spec gaps — what the docs did not pin well enough for a blind derivation

Each is reported as a **reach limit of a blind reading**, not filled in by a guess:

1. **The answer side of `CursorRetention` is unnamed.** §2.15 clause 3 and `V-11`/`F-11` say
   `"0"`-when-`floor == 0` is **ANSWERED** and the refused case is `Refused`; the landed enum
   spells the answered cases `Ahead{..}`/`FirstPage`. A blind writer can assert
   **`!= Refused`** (and did) but cannot spell the answered variant from the contract. One
   sentence in the contract naming the answer-side spellings would close it.
2. **The refused sixth configuration read has no spelling.** A.1 pin 6 names the *refused
   alternative* (an env-supplied bound) but not its variable name, so a witness cannot probe
   *the* spelling — only plausible ones, and only for the **effect**. Stated as such in `g11`.
3. **The retry after a failed trim is stated twice, in two shapes.** Clause 4's round-1 marker
   text carries *"a retry at the same `base_revision` is a `ConflictError`, never
   `PersistenceUnavailable`"*, while **O-10 item (5)** pins the retry as **`Ok`** with a strictly
   greater token and an advanced floor. Both are reconcilable only if the retry is a **new**
   mutation against the **current** revision, which neither cell says. I drove the retry as a
   fresh mutating call and asserted only what both cells can hold (Ok, greater token, floor
   advanced, value repaired) — but a witness written from clause 4's marker with a revision-based
   operation would read a `ConflictError` and call it a pass.
4. **"The bound in force" is not readable as a value.** `TRIM_MAX` is pinned as *"the bound in
   force"* and O-8 returns the effective bound, yet there is no reader for a **seam-untouched**
   store's bound other than observing 257 commits — so a boundary witness must either spend 257
   durable commits (as `g01` does) or restate `256`. A.1 pin 1's constant is `pub(crate)`, which
   makes the restatement the only in-test spelling available.
5. **The "one checkpoint write" and "the store artifact only" claims have no permitted witness
   class** beyond the observable consequence — the docs say so themselves (`G-4`, O-7's NOTE 10),
   which leaves that clause of A.2 (iii)/(c) **unfalsifiable in-process by construction**. Named
   here so it is read as a **known** residual rather than an omission of this set.
6. **"No timer/thread/writer-actor"** (A.2 (i)) and **"the journal guard is held"** (A.2's
   placement) are stated as mechanisms with no pinned observable that distinguishes a conforming
   implementation from one that acquires a second lock without contending in the observed run.
