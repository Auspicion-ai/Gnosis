# A2 — blind-greens report for the ontology + fact surfaces (`R8a`)

- **Date:** 2026-12-18. **Role:** blind-test writer (this file and the new test
  target are the only tree writes). **Unit:** `R8a`.
- **Branch / tree:** `feat/a2-blind` at `987312a` (the B1+B2+B3+4 combined tree).
- **Target:** `tests/blind_ontology_facts_greens.rs` — **35 cells**, one per
  candidate invariant of `docs/specs/ontology-facts-adversarial-report.md`
  **§3.2** (items 1–33; 11 and 16 carry a durability second leg, and 33 carries
  two races), named `bo_*` (ontology) / `bf_*` (facts).
- **Authored from the specs only:** `ontology-surface-spec.md` (§1, §3, §4, §5,
  §6, §9.1, §12), `er-01-fact-read-surface-review.md`, `er-01-fact-write-review.md`,
  `er-02-fact-lifecycle-review.md`, `4-3-facts-property-register.md`
  (P-SM-1…5, P-TP-1/2, P-IM-1), the adversarial report (§2 findings, §3
  invariants), `engine-wire-contract.md` §11/§14.7–§14.9, and `gnosis.md` §4.3.
  No `src/` and no existing test's assertions were read; the public rustdoc and
  the suite's fixture plumbing (`open_memory`/`open_path`, `create_wiki`,
  `create_document`, `update_document_meta`, `SHOW CONSTRAINTS`, `wire_handle`)
  were used as plumbing only.

## 1. Result

| | count |
| --- | --- |
| cells | **35** |
| green | **34** |
| red | **1** |
| skipped cells | **0** (five *sub-legs* skipped, §5) |

```
CARGO_BUILD_JOBS=2 cargo test --test blind_ontology_facts_greens -- --test-threads=1
# -> 34 passed; 1 failed; 0 ignored; finished in ~12 s
```

Re-run to confirm: the red is deterministic (same clause, same observed body).

### 1.1 Cell → invariant map

| report §3.2 invariant | cell | result |
| --- | --- | --- |
| 1 registry key set / builtins / counts / version | `bo01_registry_read_has_the_spec_key_set_and_builtins` | green |
| 2 version log (bounded, closed `op`, one per apply, L6 fields) | `bo02_version_log_is_append_only_and_identifies_the_declaration` | green *(bound sub-leg skipped)* |
| 3 idempotency / 409 / no `/changes` frame | `bo03_identical_redeclaration_is_a_tokenless_noop_and_a_collision_is_409` | green |
| 4 name grammar + reserved matrix | `bo04_name_grammar_and_reserved_matrix_refuse_and_write_nothing` | green |
| 5 a refusal writes no registry byte / native schema / version | `bo05_refused_declarations_write_no_registry_byte` | green |
| 6 decimal, advancing commit tokens | `bo06_commit_tokens_are_decimal_and_advance` | green |
| 7 value types; ill shapes 400; `list<float>` vs `list<int>`; defaults | `bo07_value_types_round_trip_and_ill_shapes_refuse` | green *(NaN/∞ sub-leg skipped)* |
| 8 §4.4 validation order, refusal atomicity, required/default total | `bo08_instance_write_validates_in_order_and_required_default_are_total` | **RED** (§4) |
| 9 instance page shape, total paging, bounds, u64 boundary | `bo09_instance_page_is_camelcase_total_and_page_bounded` | green |
| 10 typed identities; entity/identity mismatch | `bo10_identities_are_typed_and_mismatches_refuse` | green |
| 11 rewrite survives/prunes; delete cascades; reopen valid | `bo11_…_pruned_with_their_identity`, `bo11b_…_the_reopen_is_valid` | green |
| 12 status key required/faithful/Degraded-on-invalid | `bo12_status_key_is_required_faithful_and_degrades_on_invalid` | green |
| 13 constraints: scalar scope, existing-instance gate, native name | `bo13_constraints_are_scalar_scoped_and_validate_existing_instances` | green |
| 14 reserved seven / no drop-rename route / migration never touches them | `bo14_reserved_seven_and_the_route_surface_are_untouchable` | green |
| 15 A1/B1 entity scoping; survivor backstop after a hard remove | `bo15_entity_scoped_names_and_labels_keep_the_entities_independent` | green *(legacy-reconciliation sub-leg skipped)* |
| 16 tombstone vs hard remove; format bump; durable record; repeat no-op | `bo16_…_records_durably`, `bo16b_…_survives_a_reopen` | green |
| 17 P-SM-1 wiki scoping + home in the wiki | `bf17_facts_are_wiki_scoped_and_the_home_must_belong_to_the_wiki` | green |
| 18 P-SM-2 duplicate key is 409, no duplicate | `bf18_duplicate_key_is_conflict_with_no_duplicate` | green |
| 19 P-SM-3 grounding / replace / no dangling citation | `bf19_citations_ground_replace_and_a_rewrite_cannot_dangle_them` | green |
| 20 P-SM-4 cites **or homes** blocks the document delete | `bf20_a_citing_or_homed_fact_blocks_the_document_delete_until_deleted` | green |
| 21 P-SM-5 ghost wiki | `bf21_ghost_wiki_is_wiki_not_found_everywhere` | green |
| 22 P-IM-1 blank inputs; key as a path segment | `bf22_blank_inputs_are_refused_and_write_nothing` | green *(path-segment sub-leg skipped)* |
| 23 P-TP-1 identity/verbatim/non-decreasing time | `bf23_update_preserves_identity_and_moves_updated_at_forward` | green |
| 24 P-TP-2 page walk, bounds, snapshot cursor, u64 page | `bf24_fact_page_walk_is_lossless_bounded_and_snapshot_cursored` | green |
| 25 citation wiki/cross-wiki/missing-doc projection | `bf25_citation_projection_marks_wiki_and_cross_wiki_and_never_drops` | green |
| 26 W1 token == row == cursor; E1 view; refusals token-less; forced failure | `bf26_create_token_equals_the_change_row_and_the_feed_cursor` | green |
| 27 W2 home node resolves in the home document | `bf27_home_node_resolves_inside_the_home_document` | green |
| 28 W3 update/precondition/`update_fact` row | `bf28_update_precondition_and_the_update_fact_row` | green |
| 29 W4 delete/retired view/`delete_fact`/BROKEN reference | `bf29_delete_retires_the_fact_and_marks_references_broken` | green |
| 30 post-commit fault never loses a committed token | `bf30_a_landed_write_keeps_its_token_and_degrades_only_the_projection` | green |
| 31 all new routes 401; status exempt | `live::bo31_every_new_route_requires_the_bearer_token` | green |
| 32 route/code censuses | `bo32_route_and_code_censuses_are_the_specs` | green *(two sub-counts skipped)* |
| 33 concurrency has one winner | `bo33_concurrent_races_have_one_winner` | green |

## 2. The seam each cell asserts through (stated, not hidden)

The lib dispatcher `gnosis::relate::wire_handle` routes the CRUD/A2 table and the
three fact **write** rows; it does **not** route any of the six ontology paths or
the two fact **read** rows (its fallback renders `{"code":"not_found","message":
"no such route"}`; the two fact reads fall through to `getWiki`). The bin serves
them, so the cells use the nearest public seam and the report says which:

- **Live socket (black-box):** `bo31` (all eleven new routes, 401 + the status
  exemption), `bf17`, `bf18`, `bf21`, `bf24`, `bf25` — a spawned
  `gnosis-server` over a seeded durable store (`Live::seeded`), driven over raw
  HTTP/1.1 with `Connection: close`.
- **The bin's own store seam + the landed ontology codecs:** the ontology cells
  call `RelateStore::declare_*` / `assign_ontology_instance` /
  `list_ontology_instances` / `ontology_registry` and render the exact envelope
  with `encode_ontology_applied` / `encode_ontology_noop` /
  `ontology_result_value` / `OntologyInstancePage`. A handler that passed the
  wrong arguments to its encoder would not be caught by these cells; the socket
  layer for the same six paths is caught by `bo31`, and the row set by `bo32`.
- **`wire_handle` (the real write envelopes):** every fact **write** cell
  (`bf19`, `bf20`, `bf22`, `bf23`, `bf26`–`bf30`), whose deep assertions
  (`change_cursor`, `changes_since`, `get_fact`, `edges_for_document`,
  `fail_next_commit_for_test`) need the in-process store.

## 3. Shape notes (checked against the spec, not counted as findings)

1. **The commit token is the commit bookmark, not the change cursor.** §3.4 says
   no `/changes` frame is emitted for an ontology declaration, and
   `store.change_cursor()` stays `0` across declarations *and* instance writes
   while the tokens advance (12, 13, …). The cell asserts both facts, so the
   token's meaning (§3.2 "a decimal transaction bookmark") and the no-frame rule
   are pinned together. The fact writes are the opposite (§14.8 clause 3:
   `token == :Change.seq == the feed cursor`), asserted in `bf26`/`bf28`/`bf29`.
2. **The fact page's cursor page term is the resume position.** On `page=1` the
   served cursor is `"<commit>:2"` (U4 §2.2: "the resume token to send as the
   next request's `cursor`"), so the cell asserts the term is a canonical decimal
   resume page and that the response's own `page` is `1`, rather than pinning a
   literal `":1"`. E1 §11's `"<commit>:<page>"` spelling is otherwise unmoved.
3. **`GET /ontology/instances?type=Person` spans both entity-scoped labels.** A
   node and a relationship instance of the same type name are both returned by a
   bare `type=` query (B1's `Ont_node_…` / `Ont_rel_…` labels). The route has no
   entity param in v1 (§3.1), so `bo11b` asserts 2 for the bare type and 1 for the
   identity-filtered read. Worth stating in the consumer appendix; not a defect.
4. **A durable open below format 3 appends its own `labelScope` record.** A
   format-1 durable store therefore ends with `labelScope` + `hardRemove`; the
   cells assert the format move and the hard-remove record (not "exactly one
   record"), per §6.3/§6.1's "the format move is stated, not hidden".

## 4. The red (one finding)

### R8a-1 — a supplied `null` for a declared scalar property is accepted as "absent"

- **Cell:** `bo08_instance_write_validates_in_order_and_required_default_are_total`.
- **Spec clause:** `ontology-facts-adversarial-report.md` §3.2 invariant 7 —
  "**nulls**, nested lists, mixed lists, NaN/∞ floats and list nulls are **400**";
  `ontology-surface-spec.md` §4.1 (the value-type set is **closed**: `string`,
  `int`, `float`, `bool` and the four `list<…>` forms — no null type) and §4.3
  ("**absent and optional and no default ⇒ absent (not null)** … No implicit
  null-vs-absent ambiguity is created").
- **Expected:** `400 validation_error`, no annotation, no token — exactly as the
  sibling cells (`list null`, nested list, mixed list, wrong scalar) behave.
- **Observed:** `200` with
  `{"method":"assignOntologyInstance","resultVersion":2,"result":{"identity":
  {"documentId":"doc-1","nodeId":"n1"},"type":"Person","properties":{"name":"x",
  "nickname":null}},"commitToken":"21"}` — the write commits and the explicit
  null is stored/read exactly as the absent case, so "present-but-null" and
  "absent" are indistinguishable, which is the ambiguity §4.3 says does not
  exist. Nothing about the refusal path (token-less, atomic) is implicated.
- **Scope / severity:** LOW (no data loss; the read is still total). The other
  six §4.1 ill-shape legs are green, including the *list* null.
- **Fix shape (not this pass):** refuse a supplied `Value::Null` for any declared
  property at the instance-write boundary (`validation_error`), or state in §4.1
  that an explicit null is normalised to absent for optional properties — a
  spec-side choice, which is why the cell is left red rather than adjusted.

## 5. Skipped sub-legs (and why)

| invariant | sub-leg | why skipped |
| --- | --- | --- |
| 2 | the 256-entry truncation of `versions` | Constructing 256+ accepted declarations is a 256-declaration fixture; the cell asserts the structural bound (`versions.len() <= MAX_VERSION_ENTRIES` = 256) and one-entry-per-apply, and the constant is the read's cap. |
| 7 | NaN/∞ floats | JSON cannot carry them: `serde_json` maps a non-finite `f64` to `null`/rejects it at parse, so the payload is a **transport** outcome, never a typed-value outcome. The spec's "finite only" (§4.1) is not reachable through the wire shape. |
| 15 | the pre-A1/pre-B1 **legacy** name/label reconciliation | Needs a pre-A1 durable store (registry JSON + a legacy native constraint) as a fixture; that state is not constructible through the public API. The **declaration-time** A1 reconciliation is covered. |
| 22 | the key as a percent-encoded URL path segment (`a%2Fb`) | URL decoding is the transport's (E1 §12.1); asserting it needs a live server plus CRUD seeding of a citation. The blank-input half (both `""` and whitespace, on create and update) is green. |
| 32 | live `router()` registration count (30) and the closed `/changes` kind set (21) | Neither is exposed by a public API. The observable halves — `route_bijection()` 33 rows / 29 distinct paths / the appended rows, `ENGINE_ENDPOINTS` 11, `code_table()` 24, and every new route answering (401 without a token, §`bo31`) — are asserted. |
| 33 | declaration × instance write, fact create × document delete | The two races that are deterministic to drive (declaration ∥ declaration, update ∥ delete under one token) are driven; the other two are covered only by their sequential gates (`bf20`, `bo08`). A deterministic interleaving needs a seam the public API does not offer. |

No red was weakened or skipped; the one red above is a genuine spec deviation,
and the five skipped sub-legs are unreachable through the public/wire surface
rather than failing.

## 6. Residual — `R8b` (the property register)

The report's §3.3 gap list still owes the **property layer**; `R8a` is the blind
half only. `R8b` scope:

1. **`docs/specs/ontology-property-register.md`** — the register for the
   ontology surface: ≤ 8 rows in the PBT-gate shape, `P-<CLASS>-<N>`, each with a
   strategy id, a crisp universally-quantified invariant, and a
   generator-coverage note. Candidate partition of §3.2's items 1–16:
   registry-read totality (1, 2), declaration idempotency/conflict (3, 5, 6),
   name grammar/reservation (4, 14), value-typing totality (7, 8), identity/read
   totality (9, 10), lifecycle cascade validity (11, 12), constraint semantics
   (13, 15), migration/format idempotency (16).
2. **`docs/specs/er-01-property-register.md`** — the fact **read** register:
   wiki scoping (17), key uniqueness (18), grounding (19), delete/rewrite gate
   (20), ghost wiki (21), blank inputs (22), identity preservation (23), total
   paging (24), citation projection (25).
3. **`docs/specs/er-02-property-register.md`** — the fact **write/lifecycle**
   register: create token/row/feed (26), home resolution (27), update/precondition
   (28), delete/reference marking (29), post-commit atomicity (30).
4. **Executed property layers** `tests/props_ontology.rs`, `tests/props_er01.rs`,
   `tests/props_er02.rs` — deterministic pinned seeds, ≤ 100 cases/row, ≤ 400
   total, stop-after-5, reporting `held`/`broken` + strategy id, calling the
   public `RelateStore`/`PortStore` surface (not `src/` internals).
5. **The cells this pass could not reach** (§5): the 256-entry truncation, the
   legacy-reconciliation fixture, the percent-encoded path key, the live router
   registration count / change-kind set, and the two undriven races — these are
   the property layer's natural home (a seeded durable fixture and a raw-SQL/HTTP
   harness can reach them where a blind cell should not).

**Dated update (2026-12-18) — `R8b` LANDED, so this residual is closed.** The
three registers (`docs/specs/ontology-property-register.md`,
`er-01-property-register.md`, `er-02-property-register.md`) and their executed
layers (`tests/props_ontology.rs`, `props_er01.rs`, `props_er02.rs`) exist and
have been run; §5's five skipped sub-legs are covered or mapped (the
**percent-encoded path** leg is red — `%C3%BC` for `ü` answers 404, finding
**R8b-2**; the create × document-delete race is red — both land, finding
**R8b-1**), and the route-count census half stays with `props_a2`'s `P-TP-9`.
The mapping table and the evidence are in
`docs/specs/ontology-facts-adversarial-report.md` §5.1–§5.4.

**Dated update (2026-12-18, unit `R8c`) — both `R8b` findings are CLOSED, so this
record's red cells are green.** The percent-encoded path leg now round-trips a
non-ASCII key (`%C3%BC` ⇒ `ü`; the dispatcher decodes bytes then UTF-8, lossy on
invalid input) and the create × document-delete race has exactly one winner (the
store's `fact_home_lock` + the create's in-transaction home re-check); see
`docs/defects.md` §FIXED and the report's §6 dated `R8c` update.

## 7. Exact commands

```text
cd /var/home/rarasey/Projects/Gnosis
CARGO_BUILD_JOBS=2 cargo test --test blind_ontology_facts_greens --no-run
CARGO_BUILD_JOBS=2 cargo test --test blind_ontology_facts_greens -- --test-threads=1
# -> 34 passed; 1 failed (bo08's null leg, §4); 0 ignored; ~12 s
CARGO_BUILD_JOBS=2 cargo test --test blind_ontology_facts_greens -- --test-threads=1 \
  2>&1 | grep -E "^test result|^test "
```

No `src/` file, existing test, or tracker entry was modified; the two writes are
this file and `tests/blind_ontology_facts_greens.rs`.
