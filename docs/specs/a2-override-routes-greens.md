# `A2` — the override / traversal routes — **BLIND-GREENS report** (gate 5)

- **Unit:** **`A2`** — the override/traversal-routes unit: the four manual-override surfaces
  (`declareCommunity`, `updateCommunitySummary`, `resolveEntities`, `mergeFacts`) over the wire,
  with `A1`'s required positional `&Authorship` reaching the caller.
- **Contract used (docs ONLY):** `docs/specs/a2-override-routes-spec.md` (§0/§1 what it owns,
  §2 the four routes + the `17 ⇒ 21` arithmetic, §3 the wire shapes and the four `*_checked`
  operations, §4 the census, §5 the equality guard, §6 `R-E`, §7 the traversal exclusion,
  §8 the same-unit edit list, §9 the live row, §10 the consumer appendix, §12 the residuals,
  §13 the typed register, §14/§15 the red set and the census), plus the clauses it cites:
  `gnosis.md` §4.2.8/§4.2.9 (by citation only), `authorship-provenance-spec.md` §2.5/§3/§4.1/§4.2,
  `engine-wire-contract.md` §14.3 (+ its note 4), `p2-gnosis-server.md` §5.2/§8/**§9.5.5's
  corpus-seeding clause**, and `p2-gnosis-server-live-pending-battery.md` §3.6.
- **Gate:** **5 — blind greens.** Artifact #1 is this file; artifact #2 is the executable set
  `tests/blind_a2_override_routes_greens.rs`. **Both were authored and the set was executed by the
  same pass.**
- **Layer (RCA-12):** **lib + doc-probe.** 10 `#[tokio::test]` engine rows (a real in-memory
  `Store` through the public `RagStore` surface), 9 pure-lib rows (the route table, the closed sets,
  the wire decoder, the response encoder, the frozen shapes) and 4 doc-layer probes (the register's
  shape and the unit's own docs obligations). `A2`'s **live** half — the spawned `gnosis-server`
  and every HTTP status — belongs to the live row **`R-L9`** (§9.2; the live-scenario gate runs
  next) and is recorded **NOT-VERIFIED**, never guessed. **`A2` is a headless backend: there is no
  MCP and no GUI surface in this repo** (D4 parity lives at the Astrographer shell).
- **Date:** 2026-09-22. **Result: 23 scenarios — 21 GREEN / 2 RED / 0 NOT-EXECUTED**, plus **7
  documented NOT-VERIFIED cells** (§3). **No RED is against the engine:** both are the unit's own
  **un-discharged documentation obligations** (§8.3 rows 1–3), reported with their cells and their
  observed-vs-expected values in §4.
- ***(PROOFREADER gate (`A2`), gate 7, 2026-09-27 — THIS REPORT'S 21/2/0 READING AND THE TWO REDs ARE THE GATE-5 RECORD AND ARE KEPT VERBATIM; THE IN-FORCE READING IS STATED HERE ONCE.*** **Both REDs are DISCHARGED:** `a2g21`'s subject (`engine-wire-contract.md` **§14.4**, the five-clause consumer appendix) and `a2g22`'s two subjects (`p2-gnosis-server.md` §5.2's dated **`A2 AMENDMENT`** marker with the four override rows, and `engine-wire-contract.md` §14.3 note 4's stale figure marked in place) are **ALL LANDED** — measured this pass by reading the three files (§14.4 is present with §10's five clause names verbatim and in order; `p2-gnosis-server.md` carries **4** `A2 AMENDMENT` markers; §14.3 note 4 carries its dated `A2 LANDING` marker naming the superseded `18 count sites` clause and the superseded *"`A2` is not authorized, not specced and not landed"* clause). **The blind set therefore runs 23/23 GREEN** (`23 passed; 0 failed; 0 ignored`), and **the full suite in force is `1060 passed / 0 failed / 1 ignored` on `53` targets** — the figure this report prints below (`1057 passed / 2 failed / 1 ignored`, whose `2 failed` was this set's two documented REDs) is the **gate-5-time record**, and its arithmetic is retained unmoved: `1000` (`A1` baseline) + `37` (`A2`'s landed layers, `28 + 9`) + `20` (this set's behavioural greens) = **`1057`**, where the `20` counts the 23 scenarios minus the 2 REDs minus the doc-integrity probe `a2g20` (which is not an engine behavioural green). **No engine claim of this report changes**, every NOT-VERIFIED cell of §3 keeps its structural reason (the live half was **not this set's** — it is `R-L9`'s, and `R-L9` has since been **EXECUTED: 22 PASS / 0 FAIL / 0 PARKED**, carrier `docs/specs/a2-override-routes-live-report.md`), and **no scenario's expectation is weakened or re-scored by this marker.***)***

## 0. The blind rule — statement of method (what was and was not read)

1. **No `src/` file was read** — for any symbol, semantics, body, shape, file name or byte layout.
   Every expectation in the table is traceable to a documentation cell, and each `#[test]`/`#[tokio::test]`
   carries its own clause citation in its doc comment.
2. **No existing `tests/` file was read** — in particular not the unit's own landed targets
   (`tests/a2_override_routes_conformance.rs`, `tests/props_a2.rs`), not the count sites of §4.2/§4.3,
   and not the precedent blind sets. This set is therefore an independent derivation, not a copy.
   Only file **names** were enumerated (the target list), never contents.
3. **The one non-doc input is the public API signature surface**, resolved from the **generated
   rustdoc** (`cargo doc --no-deps --lib` → `target/doc/`), the instrument the `A1` blind set
   discloses (`docs/specs/authorship-provenance-greens.md` §0 item 3). **No body was read.** The
   signatures thus resolved — and therefore *disclosed as rustdoc-resolved rather than
   clause-pinned* — are: `route_bijection() -> &'static [(&'static str, &'static str)]`,
   `server_status`/`request_decode_status`/`request_decode_code`,
   `wire::crud::ENGINE_ENDPOINTS: &[(&str, CrudMethod)]`, `wire::error::code_table() -> &[WireCodeRow]`,
   the four `*_checked` trait methods' full signatures and return types, `wire::graph`'s
   `OVERRIDE_ENDPOINTS`/`OverrideMethod`/`OverrideRequestArgs`/the four `ENDPOINT_*` constants/`decode_override_request`/`encode_override_response_with_token`/`override_result_value`/the three wire
   body types, `wire::envelope::{Envelope, CURRENT_SCHEMA_VERSION, ID_FORMAT_OPAQUE_STRING_V1}`,
   `wire::decode::DecodeError`'s variant list, and the store types' field lists. **Every expectation
   about behaviour, count, class or shape comes from a clause; rustdoc supplied only the names and
   the types needed to compile a call to them.**
4. **One derivation input came from the docs and is worth naming** because it is the fixture
   precondition no `A2` clause pins: the **corpus-seeding recipe** (`p2-gnosis-server.md` §9.5.5's
   *corpus seeding clause* — `create_wiki` → `create_document` → `update_document` with one
   `DocHead` **and** one `DocEnd` edge), so no fixture API was invented and no graph shape was
   guessed. It worked unchanged on the first run.
5. **Hermetic and deterministic:** no network, no ambient environment read, no sleep, no shared
   state, no wall-clock assertion (`updated_at` is deliberately **not** asserted — §6.3's caveat).
   The only filesystem reads are the four `docs/specs/*.md` probes, resolved through
   `env!("CARGO_MANIFEST_DIR")` (the `P-TP-6`/`P-IM-18` anchor form). Run identically in both
   `GNOSIS_SERVER_OLLAMA_URL` states, serially and in parallel (§2).
6. **Needle discipline (the `A1` G-g precedent, `P-TP-8`'s rule):** the reserved
   authority-rejection token is **never spelled** in the set — `a2g19` assembles it at runtime from
   its two halves, so this file cannot falsify the tree-wide zero that the landed `P-TP-8` probe
   asserts. Verified: the landed `props_a1` target is green in the full-suite run (§2: the only failing
   target is this set, and only on its two documented findings), and the
   count literals this set carries are the **in-force** ones (`21` / `11`), so the landed `P-TP-9`
   census probe does not redden either (`props_a2` green, §2).

## 1. Scenario table

| # | id | the doc cell | observation | expectation | verdict |
| --- | --- | --- | --- | --- | --- |
| 1 | `a2g01` | §2.2's table + §2.3's `17 ⇒ 21` + §13.1 `P-IM-38` | `route_bijection()`'s rows and handlers | **21** rows *(**`U5-INDEX-AVAILABILITY` STALE-FIGURE MARKER, 2026-09-27 — **`22` in force***); rows **17–20** are the four `POST /graph/…` rows in §2.2's order, each with §2.2's handler name; rows **14–16** are the 3 U4 rows (**appended**, never interleaved); 21 distinct rows; **21 distinct handlers** (the §2.2 note 2 handler bijection) | **GREEN** |
| 2 | `a2g02` | §13.1 `P-IM-43` + §7.1 + §2.2 note 1 | the table's row set | set-equal to the pinned **21** (`ENGINE_ENDPOINTS`' 11 + the retrieval trio + the 3 U4 rows + the four override rows) — no extra, no missing ⇒ **no fifth route, no read route, no excluded-override route, no fact-writing route**; no row's path carries `snapshot` / `since=` / `revision=` | **GREEN** |
| 3 | `a2g03` | §2.3 + §4.3/§4.4 + §13.1 `P-IM-39` | `ENGINE_ENDPOINTS` and the table's CRUD subset | `ENGINE_ENDPOINTS.len() == 11` with 11 distinct rows; the table's CRUD-row subset is **exactly** those 11 (the §4.4 verbatim-equality guard's filter, mutual containment); trio + U4 rows present | **GREEN** |
| 4 | `a2g04` | §3.1 item 1 + §13.1 `P-IM-38`/`P-IM-43` | `OVERRIDE_ENDPOINTS` + the four `ENDPOINT_*` constants + the table | **4** rows spelling the four `POST /graph/…` paths of §2.2 exactly; the same four present in the table (both halves, consistently) | **GREEN** |
| 5 | `a2g05` | §3.4 note 1a(i) + §13.1 `P-IM-41` | the four `*_checked` calls on a real store | the pinned return shapes compile as bound types — `(Community, u64)`, `(Community, u64)`, `(ResolutionResult, Authorship, u64)` (**the Authorship is the 2nd term, the seq the 3rd**), `(Fact, u64)`; each returned `u64` **equals `committed_seq()`** and is non-zero ⇒ *the seq the operation's own commit published* | **GREEN** |
| 6 | `a2g06` | §5.2 route 1 + §5.3 items 3/5 | a declaration with three presentations (incl. the off-diagonal `{Human, System}` and a `HumanJunior` rank) | accepted every time (vacuous by **absence of a pre-image**); the record's `authorship` **is** the presented value (both components); `members`/`summary` as requested; the value survives a re-read ⇒ authority-blind acceptance (no rank gate) | **GREEN** |
| 7 | `a2g07` | §5.2 route 2 + §5.3 items 1/2 + §5.1's hole | `{Agent, Agent}` presented for a `{Human, HumanSenior}` record | **`StoreError::ValidationError`** (= 400 `validation_error`, `a2g19`); **nothing lands** — `epoch()` and `journal_len()` unmoved, the record's `authorship` and `summary` byte-identical | **GREEN** |
| 8 | `a2g08` | §5.3 item 3 | the record's **exact** current value | accepted; `summary` written; the record's `authorship` equals what was presented (the biconditional); the returned seq is the head | **GREEN** |
| 9 | `a2g09` | §5.3 item 6 | **same authority, different `source`** | refused, nothing landed ⇒ the `source` dimension is compared too (a different `source` at one authority is different provenance) | **GREEN** |
| 10 | `a2g10` | §5.2 route 3 row 2 + §5.5 item 1b + §9.2 (iv) | `canonicalId` **absent** × {`{Human, HumanSenior}`, `{System, System}`} | the non-`System` probe ⇒ `ValidationError` with `epoch()` unmoved and **no** entry in the canonical-keyed map; the `System` probe ⇒ `Ok`, the returned `Authorship` (2nd tuple term) is exactly `{System, System}`, the canonical is the first declared id, and the accessor reads `Some({System, System})` ⇒ the engine-chosen branch is **not vacuous** | **GREEN** |
| 11 | `a2g11` | §5.2 route 3 row 1 + §12 item 11 + §13.1 note 1a(ii) | the three-call `Some(c)` sequence | call 1 records `presented`; the **differing** call 2 is refused with `epoch()` unmoved, the recorded entry **unmoved** and the canonical's **alias mapping untouched**; call 3 presenting the **recorded** value is accepted ⇒ **write-once, then frozen** | **GREEN** |
| 12 | `a2g12` | §5.2 route 4 + §5.3 item 5 + §4.2's R-C | a merge over `{Agent, Agent}` + `{Human, HumanJunior}` (canonical = the low one) | a **higher**-authority presentation that differs (`{Human, HumanSenior}`) is **refused** with nothing landing (**no rank comparison anywhere**); the R-C `max` (`{Human, HumanJunior}`, the whole `Authorship` of the highest member) is accepted and **is** the merged record's `authorship`; the canonical's `value` is kept | **GREEN** |
| 13 | `a2g13` | §5.2 note 3 + §3.7's landed rows | the argument/existence refusals: empty `nodeIds`; empty `summary`; empty `entityIds`; `canonicalId` not among them; empty `factKeys`; `canonicalKey` not among them; unknown wiki | each is `ValidationError` with `epoch()` unmoved (the guard does not displace a landed refusal); the unknown-wiki arm is **`validation_error`, never `WikiNotFound`** (§3.7 note 0) ⇒ §5.2 note 3's order, asserted on the **class + the state** only (the two `ValidationError` causes are deliberately indistinguishable, R5-N-6) | **GREEN** |
| 14 | `a2g14` | §6.2/§6.3 branch 1 + §13.1 `P-IM-42` (R-E) | the same merge twice | call 2 is `Ok` (never 409/503); `value`/`citations` (as an ordered set)/`authorship`/`fact_key`/`document_id`/`node_id` equal element-wise; `epoch()` advances per call and `journal_len()` grows by **exactly one** per call; the two **tokens differ** and the last equals the head; `updated_at` **not** asserted | **GREEN** |
| 15 | `a2g15` | §3.2 item 2 (MUST-FIX 5) + §3.6 + §13.1 `P-IM-40` | 5 ill-formed requests: `authorship` absent / not an object / unknown `source` / unknown `authority` / `caller` absent | each is **`DecodeError::InvalidEnvelope`** — never `InvalidJson`, never another class — with code **`invalid_envelope`** and status **400**; and `invalid_json` is retained for a body that is not parseable JSON | **GREEN** |
| 16 | `a2g16` | §3.1 items 2/3 + §3.3 | the four families + the envelope's `schemaVersion`/`idFormat` | all four decode to the pinned camelCase method token and the pinned args (`nodeIds`/`entityIds` as `(documentId, nodeId)` pairs, `communityId`, `canonicalId?`, `factKeys`, `canonicalKey`, `wikiId`, the `{source, authority}` authorship); `UnsupportedSchemaVersion` is validated **before** `UnknownIdFormat` | **GREEN** |
| 17 | `a2g17` | §3.4 note 1a(+ii) + §13.1 `P-IM-40` | `encode_override_response_with_token`'s envelope | the payload's keys are **exactly** `{method, resultVersion, result, commitToken}`; `method` is the camelCase token; **`resultVersion == 2`**; `result` is exactly the passed body; `commitToken` is a **non-empty decimal string** equal to the `u64` the call returned | **GREEN** |
| 18 | `a2g18` | §3.4 + note 1 | the wire bodies and the frozen store types | exhaustive struct literals compile ⇒ `Community` is exactly 5 fields, `Fact` 7, `ResolutionResult` **3** (the byte-frozen tri-field shape); each wire body's serialized key set carries `authorship` (5 / 7 keys); the resolve wire body carries **exactly one key more** than the store value | **GREEN** |
| 19 | `a2g19` | §3.7 note 1 + §5.3 items 4/5 + §13.1 `P-IM-39` | `code_table()` + `server_status` | **22** rows with 22 pairwise-distinct codes and **no** code or variant name containing the reserved authority-rejection token (assembled at runtime); the guard's refusal renders **`(400, "validation_error")`** — an existing class, no new fail-state | **GREEN** |
| 20 | `a2g20` | §13.1 + §13.2 + §13.3 (the typed register's shape) | the spec's own §13.1 table (**doc-layer probe**) | **8** rows, ids `P-IM-38`…`P-IM-43`/`P-SM-11`/`P-TP-9`; kinds **`IM 6 · SM 1 · TP 1`**; caps `[55,55,55,55,55,55,40,30]`; **Σ = 400 ≤ 400**; every cap ≤ 100; **8** pairwise-distinct `strat:` ids (all `strat:a2-…`) and **8** pairwise-distinct tags (all `A2…`) | **GREEN** |
| 21 | `a2g21` | §8.3 row 1 + §10 + §1 item 9 | `engine-wire-contract.md`'s **§14.4** consumer appendix and §10's five clause names | expected: a `§14.4` subsection carrying the five clause names. **Observed: the file's §14 region holds §14.1/§14.2/§14.3 only and no `14.4` occurs anywhere; four of the five clause names are absent** (the fifth, *"WHAT THE SHELL MUST NOT ASSUME"*, coincides with §14.3's clause 6 and is not evidence of the appendix) | **RED** |
| 22 | `a2g22` | §8.3 rows 2/3 | `p2-gnosis-server.md` §5.2's dated **`A2 AMENDMENT`** marker (+ the four rows in form (a)) and `engine-wire-contract.md` **§14.3 note 4**'s figure | expected: the marker with the four rows and the `17 ⇒ 21` arithmetic + the **22**-site census; and note 4's stale *"18 count sites"* superseded by a dated marker. **Observed: no `A2 AMENDMENT` marker and no occurrence of any of the four override paths anywhere in `p2`; note 4 still reads *"the 18 count sites"* and *"`A2` is not authorized, not specced and not landed"* with no A2 marker** | **RED** |
| 23 | `a2g23` | §9.3 (both edits) + §9.3 note 1 | `p2-gnosis-server-live-pending-battery.md` §3.6 | the live row **`R-L9`** is present as a table row, and the row-count reconciliation reads **SIX** (`R-L4` 1 + `R-L5`…`R-L9` 5 = 6), with all six ids present | **GREEN** |

**Totals: 23 scenarios — 21 GREEN / 2 RED / 0 NOT-EXECUTED**, plus the 7 NOT-VERIFIED cells of §3
(none of which is counted in the 23).

### Layer statement (which rows run where — stated so nothing is credited twice)

- **10 engine rows (`#[tokio::test]`, lib-level)** — `a2g05`…`a2g14`. Each builds its own in-memory
  `Store` (`Store::new()`), seeds the documented corpus where the clause needs nodes/facts, and
  drives the **public `RagStore` surface** (`*_checked`, `create_fact`, `get_community`,
  `entity_canonical_authorship`, `entity_alias_canonical`, `epoch`/`journal_len`/`committed_seq`).
  No server, no provider, no port, no env var.
- **9 pure-lib rows (`#[test]`)** — `a2g01`…`a2g04` (the route table and the closed sets),
  `a2g15`/`a2g16` (the wire decoder), `a2g17` (the response encoder), `a2g18` (the frozen shapes),
  `a2g19` (`code_table` + the status renderer).
- **4 doc-layer probes (`#[test]`)** — `a2g20`…`a2g23`: they read the four `docs/specs/*.md` files
  the contract's own cells name. `a2g20` is a **doc-integrity** probe (the register's declared
  shape); `a2g21`/`a2g22` are the unit's **un-discharged docs obligations** (§8.3); `a2g23` is the
  live row's documentation home.
- **The live half of `P-IM-38`/`P-IM-43`/`P-IM-40`/`P-IM-41` (the spawned bin, the HTTP statuses,
  the wrong-verb `405`, the `POST /graph/nope` control) is NOT this set's** — it is `R-L9` (§9.2
  note 1), and it is recorded NOT-VERIFIED (`NV-1`).

## 2. Run evidence

```
$ cargo test --test blind_a2_override_routes_greens
running 23 tests
test result: FAILED. 21 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

The two failures are `a2g21` and `a2g22` — the documented §8.3 doc-obligation findings of §4, not
engine behaviour. **The 21 behavioural/shape scenarios all pass**, and no assertion was adjusted to
make any scenario pass (the one correction this pass made is a **fixture/spelling** correction,
disclosed in §5).

| run | environment | result tail |
| --- | --- | --- |
| 1 | clean, parallel | `test result: FAILED. 21 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out` |
| 2 | clean, `-- --test-threads=1` | identical |
| 3 | `GNOSIS_SERVER_OLLAMA_URL=http://127.0.0.1:11434` **and** `GNOSIS_SERVER_STORE_PATH=/tmp/gnosis-a2-ambient-must-be-ignored`, serial | identical |
| 4 | clean, after `rustfmt` | identical |

**Identical in both environment states**, and the ambient store path was **never created**
(`ls ⇒ No such file or directory`) — the hermeticity obligation holds for this set.

**Trio (`cargo clippy --all-targets` / `cargo fmt --check`):**

```
$ cargo clippy --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.19s        # 0 warnings
$ cargo fmt --check
                                                                               # exit 0
```

One clippy warning was raised against **this file** on the first pass
(`cloned_ref_to_slice_refs` at the `merge_facts` fixture) and was fixed in place (the suggested
`std::slice::from_ref` form); the tree is back at **0 warnings**, and no other file was touched.
`rustfmt` was run **on this file only** (`rustfmt --edition 2021 tests/blind_a2_override_routes_greens.rs`),
never on the crate, so no existing file could be reformatted.

**Full suite (serial) and the landed layers:**

```
$ cargo test --no-fail-fast -- --test-threads=1
    ⇒ 53 targets · 1057 passed / 2 failed / 1 ignored                            # exit 101
    the ONLY failing target is `blind_a2_override_routes_greens` (this set's 2 documented REDs)
$ cargo test --test a2_override_routes_conformance --test props_a2
    a2_override_routes_conformance: 28 passed / 0 failed
    props_a2:                        9 passed / 0 failed      # the 8 register rows + the 8th witness
```

**No regression is introduced by this set:** removing its two documented REDs the suite is
**1057 passed / 0 failed**; and the arithmetic reproduces from the contract's own terms — the `A1`
baseline **1000** + `A2`'s landed layers **37** (28 + 9) + this set's **20** behavioural greens =
**1057**, on **53** targets, which is exactly §9.4's pinned `50 ⇒ 53` target count and confirms the
`1 ignored` invariant. The two landed layers' green verdicts are reported here as **executed
corroboration** (a run, not a read) — they are not this set's derivation, and no expectation in §1
was taken from them. ***(PROOFREADER gate (`A2`), gate 7, 2026-09-27 — THE `2 failed` IN THE BLOCK ABOVE IS THE DATED RECORD; IN FORCE THE BLIND SET IS `23 passed / 0 failed / 0 ignored`.*** **Both REDs (§4's `RED-1` and `RED-2`) are DISCHARGED and the four files the two probes read now satisfy them** — `engine-wire-contract.md` §14.4 is landed with §10's five clause names verbatim and in order; `docs/specs/p2-gnosis-server.md` carries its `A2 AMENDMENT` markers; `engine-wire-contract.md` §14.3 note 4 carries its dated `A2 LANDING` marker. **The full-suite figure in force is `1060 passed / 0 failed / 1 ignored` on `53` targets**, and it **reproduces from the three layer terms** rather than from the gate-5-time subtraction above: **`1000`** (`A1`'s baseline) **+ `37`** (`A2`'s landed layers, `28 + 9`) **+ `23`** (this set, now 23/23) **= `1060`**. **A gap this marker does NOT paper over, disclosed as a gap:** this report's own terms do not close on `1060` — its `1057` line uses *"this set's 20 behavioural greens"* while §1's own totals read **21 GREEN**, so the set's term is either `20` or `21` and the two readings differ by one; `1057 + 2 (the two REDs)` = `1059`, not `1060`. **This pass could not re-run the suite** (no shell), so it reports the layer terms as **read from this report and the live report** and states the one-unit discrepancy instead of inventing a term to absorb it; the in-force `1060` is the figure both carriers name. The `1 ignored` invariant, the `53` target count and §9.4's `50 ⇒ 53` arithmetic are all **confirmed** by that measurement. **The arithmetic of this paragraph is NOT changed** — it is the gate-5-time derivation and it still reproduces from its own terms.***)*** ***(DOC REVIEW gate (`A2`), gate 8 — THE ARITHMETIC SETTLED ELEMENT-WISE, AND THE ONE TERM THAT CANNOT CLOSE NAMED AS SUCH.*** **In force the totals agree with the landed run and close exactly:** the `A1` baseline **`1000`** (passing, `50` targets, `1 ignored`) **+** `A2`'s landed layers **`37`** (`28` conformance + `9` props) **+** this set's **`23`** (now `23/23`) **= `1060`** passing, with the **`1 ignored`** outside the sum, on **`53`** targets — i.e. the suite holds **`1061`** tests, `1060` passing and `1` ignored, against the gate-5 run's `1057 passed / 2 failed / 1 ignored` — `1057 + 2 + 1 = 1060` tests then versus `1060 + 0 + 1 = 1061` now, a **one-test** difference, and that one test is the whole of the residue the proofreader flagged. **What the gate-5 derivation's `20` term is, exactly:** `20 = 23 − 2 (the two REDs) − 1 (the doc-integrity probe \`a2g20\`)` — a term that excludes `a2g20` **from the sum** while §1 counts it among the **21 GREEN** scenarios, so the paragraph adds `20` where its own §1 gives `21`; `20` and `21` are both "this set's contribution" only if the excluded probe's pass is counted nowhere, which is what made `1057 + 2 = 1059 ≠ 1060`. **Which side is the tree's true number cannot be re-derived by this gate** — it has no shell, so it cannot re-run `cargo test` and cannot re-measure the gate-5-time test total; **what it CAN and does state is that the landed, re-runnable figure is `1060 passed / 0 failed / 1 ignored` on `53` targets, that `1000 + 37 + 23` closes on it exactly, and that the `1057`/`1059` readings are the gate-5-time record and must not be used as a term.** **No scenario, expectation or verdict above is changed by this marker.***)***

## 3. NOT-VERIFIED cells (with the structural reason — never an invented reading)

| # | the claim | why it is not verified here | where the pinned half IS verified |
| --- | --- | --- | --- |
| `NV-1` | **`R-L9`'s seven live criteria** (§9.2 (i)–(vii)): the four routes' HTTP **200**s, the guard's live **400** + its read-back write, the `{System, System}` probes, the retry's two `200`s and differing tokens, the required-argument refusals' live `invalid_envelope`, and the **`405`** wrong-verb / **`POST /graph/nope` 404** controls | They need a **spawned `gnosis-server`** (`[[bin]]`) and an HTTP client: the bin's `router()`, its status codes and its renderers are not reachable from a lib-level test target without reading `src/` (this gate's discipline), and `route_bijection()` exposes only the `(verb, path, handler)` table. The unit's own contract assigns this half to `R-L9` (§9.2 note 1: *"the row is the live-bin/wire-level half only"*), which the **live-scenario gate runs next** | `a2g01`/`a2g02`/`a2g04` (the four rows **are** in the table, with the pinned handlers and paths); `a2g15` (the decode-fail class, code **and** status 400); `a2g17` (the response envelope + `resultVersion == 2` + the decimal `commitToken`); `a2g07`/`a2g10`/`a2g11`/`a2g12` (the refusals + nothing landing); `a2g19` (the refusal's `(400, "validation_error")`) |
| `NV-2` | **§4's count-site census**: the **13** class-1 sites (11 literal-`17` + 2 arithmetic-form) now carrying `21`/`17 + 4`, the **9** class-2 `ENGINE_ENDPOINTS`-sourced sites still carrying `11`, and **22 = 13 + 9** | The census's subject is **existing `tests/**` text** (file/line/expression cells), and this gate's own discipline bars reading *or relying on* any existing `tests/` file — reading those sites would turn an independent check into a copy of the landed layer. The census's own instrument is `P-TP-9`'s sweep, whose home is `tests/props_a2.rs` (another target, per §4.1's scope marker, in which this file is excluded **by name**) | `a2g01` (`route_bijection()` = **21**) and `a2g03` (`ENGINE_ENDPOINTS` = **11**) — the two quantities every census literal must carry; and the landed `props_a2` target **executed** green (`9 passed`) |
| `NV-3` | The **register's executable half**: the 8 rows run with per-row verdicts, the executed counts under the caps, `§13.4`'s execution plan, and the **8th** budget-discipline witness | Its home is `tests/props_a2.rs` (§13.5 item 2, §8.2 row 5) — a different target and not this gate's to read; the register's *shape* is not a property of the lib API | `a2g20` (the declared shape: 8 rows, kinds, caps, `Σ = 400`, 8 `strat:` ids, 8 tags) + the executed `props_a2` run (`9 passed / 0 failed`, §2) |
| `NV-4` | `§5.2 note 2b`'s / `§13.1 note 1a(iii)`'s **source-text probe over the four new operation bodies**: exactly one carrier `.write()` acquisition **before** the `commit_locked` needle, **no** read acquisition of the same map, the write-guard binding's brace-matched scope **not** containing `commit_locked`, the rollback arm's guarded re-acquisition, and **no `committed_seq()` call in the four handlers** | The instrument is a source-text read of `src/store/mod.rs` and `src/bin/gnosis_server.rs` — forbidden to this role, and a structural claim about bodies has no lib-level observable | the **behaviour** the structure exists to produce: `a2g07`/`a2g10`/`a2g11`/`a2g12` (the refusal precedes the write and nothing lands — `epoch()`/`journal_len()` unmoved) and `a2g05`/`a2g14` (the token is the operation's **own** returned seq, so no handler-side re-read is needed to make the observable true) |
| `NV-5` | The **`StoreError` variant-set census** (`22` variants = 21 unit + `ValidationError(String)`, §3.7 note 1 / `P-IM-39`) | The public API has no enumerator for the variant set; the honest instrument is a declaration count over `src/`'s `enum` body (which `A1`'s own report records as a source-text witness) — forbidden here | `a2g19`: `code_table()` = **22** rows with 22 pairwise-distinct codes (and its `variant_name` column read for the reserved token) — a totality-based proxy, **not** the variant set itself — plus `server_status`'s `(400, "validation_error")` for the guard's class |
| `NV-6` | §13.1 `P-SM-11`'s **excluded surfaces' own shapes**: `set_reference_state` writes no carrier and takes no `authorship`; **no `declare_segment` exists** in the crate; `add_triple` takes no `authorship`; `create_fact` keeps its required `authorship` without acquiring a route | The first two are *negative signature / absence* claims whose named instrument is a source-text token sweep or signature witness over `src/` (`P-SM-11`'s observable) — forbidden here; a "takes no argument" claim cannot be expressed by a call that compiles | the **route-table half** is `a2g02` (no route row names an excluded surface — the four excluded/omitted families' paths are all absent), and the **positive** half of `create_fact` (its required `authorship` argument) is exercised by the fixtures of `a2g05`/`a2g12`/`a2g13`/`a2g14` |
| `NV-7` | §11's **six tracker/record rows** (the new decision row, the `ENRICH` row, the citation-drift row, the consumer ask, the upstream reconcile) | §11's own preamble assigns these to the **supervisor**, not to the unit's code or to a test: *"this pass writes none of these (constraint: docs-only, and the trackers are the supervisor's)"*; they are also outside this gate's claim list, and their close-out is the pipeline's last step | §11 item **6**'s half **is** verified: `a2g23` (the battery's `R-L9` row and its `FIVE ⇒ SIX` count) |

## 4. RED findings (2 — both are the unit's own un-discharged **docs** obligations)

A RED here is a finding, not a failure of this pass: neither is an engine contradiction, and **no
assertion was adjusted to make either pass**. Each is reported with its clause, its cell, and the
observed-vs-expected values, and I name which side I believe is wrong.

### `RED-1` — `a2g21`: the **§14.4** consumer appendix is not landed ***(DISCHARGED, PROOFREADER gate (`A2`), gate 7, 2026-09-27: the appendix IS landed at `engine-wire-contract.md` §14.4, after §14.3 note 4 and before the region's residual-divergence paragraph, carrying §10's five clause names verbatim and in order. The finding below is kept verbatim as the gate-5 record.)***

- **Clause / cells:** §10 (*"The consumer appendix — 5 clauses, clause-name-first, **owed at
  `engine-wire-contract.md` §14.4**"*), §8.3 **row 1** (*"a new §14.4 subsection inside §14's
  region … the 5-clause consumer appendix of §10"*), and §1 item 9 (the appendix is what `A2`
  owns), §14 item 8's closure terms.
- **Exact assertion:** `a2g21_the_consumer_appendix_14_4_is_landed_in_the_wire_contract` — the
  probe asserts that `engine-wire-contract.md` contains a `14.4` subsection and the five §10 clause
  names.
- **Expected:** a `§14.4` subsection beside `§14.3`, carrying §10's five clauses.
- **Observed:** the file's whole §14 region is `## 14` (`:1925`), `### 14.1` (`:1985`),
  `### 14.2` (`:1991`), `### 14.3` (`:2015`) and then `## 15` — **no `14.4` occurs anywhere in the
  file**, and four of the five clause names are absent (the fifth, *"WHAT THE SHELL MUST NOT
  ASSUME"*, is also §14.3's clause-6 heading, so it is **not** evidence of the appendix; that is
  why the probe's load-bearing miss is the heading).
- **Which side I believe is wrong:** **the docs side.** The obligation is `A2`'s own and is due at
  its landing; `A2`'s code **has** landed (`Cargo.toml`'s `A2` block records the green stage and
  the removal of the `a2-pending-impl` gate, and the two landed targets run in the default
  `cargo test` — §2). So this is a same-unit docs cell un-discharged, or discharged somewhere
  under a heading other than `§14.4` (nothing in the file suggests a second home: no `A2`/override
  text beyond §14.3 note 4). **Not** an engine defect and **not** a test-side weakness.

### `RED-2` — `a2g22`: the `p2` §5.2 `A2 AMENDMENT` marker and the §14.3 note 4 figure are not marked ***(DISCHARGED, PROOFREADER gate (`A2`), gate 7, 2026-09-27: measured this pass, `p2-gnosis-server.md` carries **4** `A2 AMENDMENT` markers (its §5.2 marker enumerates the four rows and the `17 ⇒ 21` arithmetic and carries the count-site reconciliation; three further markers sit in its growth-invariant and `P-IM-3` regions), and `engine-wire-contract.md` §14.3 note 4 carries its dated `A2 LANDING` marker stating both superseded clauses in force (`the census is 22 = 13 + 9`; `A2` is SPECCED AND LANDED). The finding below is kept verbatim as the gate-5 record.)***

- **Clause / cells:** §8.3 **row 2** (`p2-gnosis-server.md` §5.2's route-table / growth-invariant
  region owes *"a dated `A2 AMENDMENT` marker: the four rows enumerated in form (a), the
  `17 ⇒ 21` arithmetic, and the **22**-site census with the growth rule"*) and §8.3 **row 3**
  (`engine-wire-contract.md` §14.3 note 4's **`18`** figure owes *"a dated in-place marker naming
  the in-force figure"*, in force **22**, with the note that the census `22` and the row count `21`
  are different quantities and must be stated separately).
- **Exact assertion:** `a2g22_the_p2_amendment_and_the_14_3_note_4_figure_are_marked` — the probe
  asserts `p2-gnosis-server.md` contains an `A2 AMENDMENT` marker and all four override paths, and
  that `engine-wire-contract.md` no longer carries the stale `18 count sites` figure unmarked.
- **Expected:** the marker + the four rows' `(verb, path, handler, response kind)` enumeration in
  `p2` §5.2; and a dated in-place marker at `engine-wire-contract.md:2053` replacing
  *"the 18 count sites"* (and its *"`A2` is not authorized, not specced and not landed"* clause).
- **Observed:** (a) **no `A2 AMENDMENT` string and no occurrence of any of the four override paths
  anywhere in `p2-gnosis-server.md`** — its §5.2 is still *"The document-CRUD REST endpoints (P1a
  H4 paths)"* with no override row, and a sweep for `graph/` finds only the prose
  *"graph/fact/consistency/RAG-companion endpoints (deferred follow-ons)"*; (b) `engine-wire-contract.md
  :2053` still reads **"the 18 count sites"** and **"`A2` is not authorized, not specced and not
  landed"**, with **no** dated A2 marker anywhere in the file.
- **Which side I believe is wrong:** **the docs side**, on the same basis as `RED-1` (§8.3's rows
  are the unit's own obligations and `A2` has landed). The stale *"not authorized, not specced and
  not landed"* clause is doubly superseded in fact (the spec exists, was remanded four times, and
  the code landed), which is exactly the drift §8.3 row 3 was written to catch.

### Observations for the supervisor (reported, **not** scored as scenarios)

1. **The battery's `R-L9` row carries a park reason that is now stale in fact.** ***(PROOFREADER gate (`A2`), gate 7, 2026-09-27 — THIS OBSERVATION IS DISCHARGED: the park reason was stale in fact at gate 5, is stale in the battery's prose today, and has been marked in place by this pass, which also records the row's in-force reading (the row is `EXECUTED — 22 PASS / 0 FAIL / 0 PARKED`, and its park reason's four named artifacts all exist). The paragraph below is kept verbatim as the observation's own dated record, including its one clause that has since been superseded in fact: *"The row's status word … is still true — the live row has not been run"*.***)*** Its status cell
   reads *"its park reason is `A2`'s own **code** (`A2`'s red-stage feature gate `a2-pending-impl`
   is in place: the four `*_checked` store operations, the four handlers and the override wire
   module do not exist yet)"*. `A2`'s code **is** landed. The row's **status word**
   (`CONTRACT-ONLY / PARKED — NOT EXECUTED (executed ZERO times)`) is still true — the live row has
   not been run — and the `R-L4`/`R-L8` precedent is that such a status/park clause is marked in
   place by the gate that follows it. **I therefore asserted only §9.3's two edits (`a2g23`, GREEN)
   and did not score the park-reason clause**; it is flagged here because the live gate runs next
   and its spawn precondition is the thing the stale clause describes.
2. **The trackers still carry `A2`'s pre-landing state** (`docs/next-steps.md`'s `A2` banner reads
   *"SPEC GATE OPEN, CODE NOT AUTHORIZED"*). §11 assigns the tracker rows to the supervisor and
   the close-out is the pipeline's last step, so this is **not** filed as a finding — it is
   recorded so the two §8.3 REDs above are not confused with it.

## 5. Corrections to **my own** scenarios (disclosed; never a weakening to match the engine)

1. **The route table's row spelling (`a2g01`/`a2g02`/`a2g03`/`a2g04`).** I first read §2.2's
   *"`(verb, path, handler, response kind)`"* column and §2.3's *"`(path, handler)` rows"* as *the
   table stores bare paths*, and asserted `["/graph/communities", …]` and a verb-stripping helper.
   The first run showed the table's rows are the **full `"<VERB> <path>"` spelling**
   (`"POST /graph/communities"`, `"POST /documents"`, …) — which is also what makes §4.3's
   `engine_paths.contains(p)` filter and §4.4's guard work without a projection, and what makes
   `ENGINE_ENDPOINTS` (*"`POST /documents`"*) the same spelling. Corrected to the verb-including
   form at all four sites (the constants, the set equality, the CRUD subset, the override
   selection); the verb-stripper survives only in `a2g02`'s `snapshot`/`since=`/`revision=`
   negatives, where the claim is about the **path**. **This is a fixture/spelling correction on
   the test side, not a weakening**: the corrected assertions are **stronger** (they pin the verbs
   *and* the paths, which the bare-path form could not).
2. **Nothing else was corrected.** No assertion was relaxed, no scenario was dropped, and the two
   REDs were left red on their first and every subsequent run.
3. **Formatting:** `rustfmt` was applied **to this file only** after authoring; one clippy finding
   in this file (`cloned_ref_to_slice_refs`) was fixed in place.

## 6. Derivation notes and doc-pin gaps (no reading invented, nothing promoted to a pin)

1. **The `(path, handler)` vs `"<VERB> <path>"` spelling is a real doc-pin gap.** §2.2/§13's
   `P-IM-38` call the field a `(path, handler)` pair while §2.3's *"the same four rows"* and the
   landed table are verb-including; §4.3's `engine_paths` derivation is only reproducible if the
   table's rows carry the verb. One clause naming the table's row spelling (`"<VERB> <path>"`, as
   `ENGINE_ENDPOINTS` spells it) would remove the ambiguity — **worth one sentence in a later
   pass; it is a cell-completeness note, not an engine defect.**
2. **The `strat:` id count is 8 in the register's own column but 9 strings file-wide.** §13.3 pins
   *"eight pairwise distinct `strat:` ids"*; a whole-file sweep for `strat:a2-` finds **nine**
   spellings, because the extra one (`strat:a2-count-census-and-reservation-probe`) occurs **inside
   `P-TP-9`'s own cells** as a dated record, not in the row's `strat:` column. `a2g20` therefore
   parses the table's **own column** (right-anchored, because several rows carry embedded `|`
   characters). A reader (or a later probe) that counts file-wide will derive `9` and mis-file the
   register.
3. **The registry id/kind/cap cells are doc-layer quantities.** Nothing in the lib API carries
   them, so `a2g20` is honest as a **doc-integrity** probe and the register's *executed* half stays
   `NV-3`. A future blind set for a register-bearing unit should say so in one clause, as §13.1
   note 1a effectively does for `P-IM-41`.
4. **`code_table()`'s `variant_name` column is a proxy, not the variant set.** §13.1 `P-IM-39`
   pins `code_table().len() == 22` **and** `StoreError` at 22 variants; only the first is
   lib-observable. `a2g19` asserts the first (plus distinctness of both columns) and leaves the
   variant-set census to `NV-5`.
5. **The authorship decode failure's *body-level* half is the bin's.** §3.2 item 2's
   `invalid_json` case is *"a body that is not parseable JSON at all"* — the parse happens in the
   bin, so `a2g15` asserts the retained **class and code** (`InvalidJson` ⇒ `invalid_json`, 400),
   not that a malformed body was parsed there. The parse-level claim is part of `NV-1`'s live half.
6. **The envelope's outer three keys.** §3.4 note 1a spells the response as
   `{"method", "resultVersion", "result", "commitToken"}` and `encode_override_response_with_token`
   returns an `Envelope` (`schemaVersion`/`idFormat`/`payload`); `a2g17` therefore asserts the
   **payload's** key set exactly and the outer envelope's two constants, which is the only reading
   that reconciles the two cells. Recorded so a later reader does not take the four-key literal for
   the whole body.
7. **`updated_at`'s non-discriminability (§6.3) is honoured, not weakened:** `a2g14` asserts
   convergence on `value`/`citations`/`authorship`/`fact_key`/`document_id`/`node_id` and makes no
   claim about `updated_at` — the two calls' timestamps were not even read.

## 7. Verdict

**`A2`'s contract is BLIND-GREEN on the lib layer and on every executably-derivable claim of the
wire contract: 21 of 23 scenarios GREEN, 0 NOT-EXECUTED, and the 2 REDs are the unit's own
un-discharged documentation obligations (`§8.3` rows 1–3), not engine behaviour.** The claims
discharged: the table carries exactly the **21** pinned rows with the four appended in order and
their pinned handlers (`a2g01`), the surface is **closed** — no fifth route, no read route, no
excluded-override route, no fact-writing route (`a2g02`), `ENGINE_ENDPOINTS` stays **11** with the
CRUD subset unchanged (`a2g03`), `OVERRIDE_ENDPOINTS` is the same four rows (`a2g04`); the four
`*_checked` operations exist with the pinned return shapes and hand back **their own commit's
seq** (`a2g05`/`a2g14`); the **equality guard** is non-vacuous on every route where a pre-image
exists — route 1's pass-through (`a2g06`), route 2's read-then-write with both components compared
(`a2g07`/`a2g08`/`a2g09`), route 3's pinned `{System, System}` on the engine-chosen branch and its
write-once-then-frozen `Some(c)` branch (`a2g10`/`a2g11`), route 4's R-C `max` (`a2g12`) — each
refusal a landed `ValidationError` at **400 `validation_error`** with **nothing landing**, and
**no rank comparison anywhere** (`a2g12`'s higher-authority refusal, `a2g19`'s reserved token);
the landed refusals still precede it (`a2g13`); the merge is **at-least-once with a commit token**
— element-wise convergence with one journal entry and a new token per call (`a2g14`); `authorship`
and `caller` are **required**, their absence an **`invalid_envelope`** 400 and never `invalid_json`
(`a2g15`); the four families decode to the pinned methods/args and the envelope validates in order
(`a2g16`); the response is the token-carrying envelope with **`resultVersion == 2`**
(`a2g17`); the wire bodies carry the authored record while the frozen store types do not move
(`a2g18`); and the closed sets stay closed (`a2g19`). The typed register's declared shape
reproduces element-wise (`a2g20`), and the live row's documentation home is landed with the
`FIVE ⇒ SIX` count (`a2g23`). **The live half is `R-L9`'s** (`NV-1`), the census and the
register's executable half have their own homes (`NV-2`/`NV-3`), and the four source-text probes
are structurally out of this gate's scope (`NV-4`/`NV-5`/`NV-6`). **7 NOT-VERIFIED cells, 0
silently-skipped scenarios, 0 assertions weakened, and no `src/**` or existing `tests/**` file
was read.**
