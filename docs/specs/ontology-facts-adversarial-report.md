# A2 — adversarial review of the ontology + fact surfaces

- **Date:** 2026-12-17. **Role:** adversarial reviewer (read-only; this file is the
  only tree write). **Gap:** A2 (ontology O1–O6 + M1/M2 + A1; facts ER-01
  E1/E2, ER-01W W1, ER-02 W2–W4).
- **Tree:** `main` is `ed6362b` (the pre-A1 state named in the brief); the
  worktree is the unmerged A1 branch `fix/ontology-constraint-entity` at
  `7ac746d` (`git show --stat 7ac746d` touches only
  `docs/next-steps.md`, `docs/specs/ontology-surface-spec.md`,
  `src/ontology.rs`, `src/relate/store.rs`, `tests/ontology_live.rs`,
  `tests/ontology_surface_conformance.rs`, `tests/ontology_wire_conformance.rs`).
  Everything outside those files is byte-identical to `ed6362b`. **All A1
  statements below are reviewed post-A1 (`7ac746d`).**
- **Verdict:** the surface is substantially sound — the old type-scoped
  constraint collision is fixed at the declaration level, the fact token/row
  machinery and the P-SM-4 lifecycle hold, and no CRITICAL finding exists. But
  the **invalid-registry path is a wire-level dead end with a green status in
  the window**, a **document rewrite can dangle a committed fact's grounding**,
  and the A1 **shared-label** residual has a migration edge that silently drops
  the surviving entity's native backstop. Details below.

## 1. Scope and method

### 1.1 What was read

Specs: `ontology-surface-spec.md` (§0–§12.3, esp. §3, §4.3–§4.6, §5.1–§5.6,
§6.1–§6.5, §12.3), `er-01-fact-read-surface-review.md`,
`er-01-fact-write-review.md`, `er-02-fact-lifecycle-review.md`,
`relate-cutover-spec.md` (§25–§27 status and the §18–§27 ontology/fact grep
hits), `engine-wire-contract.md` (§11 map/status, §14.7–§14.9),
`4-3-facts-property-register.md`, and the canonical `gnosis.md` §4.3–§4.4.

Code: `src/ontology.rs`; `src/relate/store.rs` (registry load/validation,
declaration paths, instance write/read, hard remove, rename, A1 reconciliation,
facts, document delete/rewrite, change rows); `src/relate/wire.rs` (the lib
dispatcher's parity arms); `src/relate/port.rs` (commit epoch, status
producer); `src/bin/gnosis_server.rs` (routes/handlers/status); `src/server.rs`
(the 33-row bijection); `src/wire/ontology.rs`, `src/wire/graph.rs`,
`src/wire/error.rs`, `src/wire/status.rs`.

Tests read or grepped (not all run): `ontology_surface_conformance`,
`ontology_wire_conformance`, `er01_fact_read_surface`,
`er01_fact_write_surface`, `er02_fact_lifecycle`, `ontology_live`, plus the A1
cells in the conformance target.

### 1.2 What was run

Targeted (not the full 1002-cell suite; the A1 full-suite claim is **UNVERIFIED**
here):

| target | result |
| --- | --- |
| `tests/ontology_surface_conformance.rs` | **56 passed / 0 failed** (includes the four A1 cells) |
| `tests/er02_fact_lifecycle.rs` | **16 passed / 0 failed** |
| `tests/er01_fact_read_surface.rs` | **19 passed / 0 failed / 2 ignored** (the two benches) |

`cargo test --no-run` built the lib and the three targets
(`CARGO_BUILD_JOBS=2`, `debug=1`); the server bin used by the live probe is the
pre-existing `target/debug/gnosis-server` (13:44, pre-A1; the fact code is
unchanged by A1). `cargo build`, `fmt` and `clippy` were not separately re-run.

**External reproduction** (the only scratch work; no source/test change — this
report is the one tree write stated at the top):

```text
# lib-level probes: 13 cells = 8 distinct findings (7 red finding cells + the
# passing H1 reproduction) + 2 second legs (H2, M2) + 2 genuine held results +
# 1 disproved slash-key cell
cd /tmp/opencode/a2probe && \
  CARGO_TARGET_DIR=/var/home/rarasey/Projects/Gnosis/target CARGO_BUILD_JOBS=2 \
  cargo test --test probe -- --nocapture --test-threads=1
# -> running 13 tests; 3 passed; 10 failed (each failure quotes its finding)
# source: /tmp/opencode/a2probe/tests/probe.rs
# full log: /tmp/opencode/a2probe-final.out

# live fact-key/route probe (spawned the built `gnosis-server`, one process,
# killed on trap; exercises create/read/update/delete with percent-encoded keys)
bash /tmp/opencode/factkey_probe.sh
```

The lib probes use the public `RelateStore`/`Store` API and `SHOW CONSTRAINTS`
through `store.engine().connection()` (the same measured surface the M1/M2 tests
use). The lib methods are the ones the wire handlers call
(`declare_ontology_property`/`assign_ontology_instance`/`delete_document[_changed]`/
`create_fact[_changed]`/`update_fact_changed`/`delete_fact`; e.g. the bin
delegations at `src/bin/gnosis_server.rs:246`, `:420`, `:1386`, `:1496`,
`:1542`), so the findings are not lib-only. The live probes use the compiled
`target/debug/gnosis-server` (built
13:44, pre-A1; the fact code is unchanged by A1) and the Bearer token from the
hand-over line. Everything not reproduced is marked **UNVERIFIED**.

## 2. Findings

**Counts:** CRITICAL **0** · HIGH **3** · MED **4** · LOW **9**.

### H1 — A required-property declaration over existing instances commits an invalid registry and 503-locks the only repair path

- **Claim.** Declaring a `required:true` property on a type that already has an
  instance without that property commits, bumps the version, and runs the
  post-commit validator; the registry becomes `valid:false`. The only write that
  could add the missing value is `assign_ontology_instance`, which begins with
  `if self.ontology_invalid() { return EngineUnavailable }` — so the engine
  refuses the repair. There is no wire route to alter or drop the property, and a
  re-declaration with `required:false`/a default is a `409` (changed definition).
  Tombstoning does not clear the finding (`collect_ontology_validation_errors`
  does not skip deprecated types), and a hard remove is refused while instances
  exist. The store is stuck in `Degraded` + 503 until a store-level operator
  rename or direct store edit.
- **Evidence.** `src/relate/store.rs:1009-1144` (the property path has no
  existing-instance check; it only calls `refresh_ontology_validation()` at
  `:1187`), `:2662-2664` (the 503 guard). Probe
  `required_property_declaration_over_existing_instances_locks_the_write_path`
  (13-cell run) prints:

  ```text
  after required declaration: valid=false errors=["annotation in \"Ont_Person\" is missing required property \"name\""]
  repair write: Err(Store(EngineUnavailable))
  ```

- **Spec conflict.** `ontology-surface-spec.md:903-908` (data inconsistency
  opens `Degraded`, "declarations remain allowed so an operator can re-declare a
  type and repair"; instance writes refuse 503) and `:938-944`/C-6
  (`:1173-1177`). The analogous constraint path does pre-validate:
  `validate_constraint_against_existing` (`src/relate/store.rs:2565-2610`,
  §5.6) and `declare_ontology_constraint` calls it at `:1372`. A required
  property is an implicit `exists`; the property path is missing the same gate.
- **User impact.** One ordinary declaration (`name` required) bricks every
  ontology instance write; the shell sees `Degraded` and a 503 with no corrective
  call. A consumer cannot even fix the offending instance because the 503
  guard fires first.
- **Fix shape (unit, no code).** `A2-R1a`: validate a `required:true` (and a
  `default`-less) property against the existing annotation set before the
  declaration commits, listing the offending identities (the §5.6 shape), and
  refuse 400; or, if a declaration may legitimately invalidate, keep a
  write path open for the repair (e.g. allow an instance write that satisfies
  the new property, or add an explicit repair/prune operator path). Add a
  conformance cell for both the refusal and the repair.

### H2 — Document delete/rewrite orphan annotations; the status stays `Ready`/`valid:true` mid-session, and the next open is `Degraded` + 503 with no prune path

- **Claim.** `delete_document` deletes `:Edge`, `:N`, `:Known` and `:Doc` rows but
  not the type-scoped `:Ont_<Type>` annotation rows. A document rewrite deletes
  every `:N`/`:Edge` row and recreates the client's graph; annotations keyed to
  nodes/edges the rewrite dropped become orphans. Validation runs only at open
  and after ontology declarations/migrations, not after document mutations, so
  `GET /ontology` keeps serving `valid:true` and the status producer keeps
  `Ready`; the public store-level *integrity* read `ontology_integrity()` (no
  wire route) already sees the orphan.
  On the next durable open the boot validator sets `valid:false` and all instance
  writes become 503. There is no wire route to prune an annotation and no
  `prune_ontology_orphans` store method, so the invalid state is not repairable
  through the landed surface.
- **Evidence.**
  - `src/relate/store.rs:5072` (the `:N` delete), `:5068-5078` (the delete
    sequence; no `Ont_*`), `:4254-4262` (the rewrite deletes every node/edge).
  - `:535` (validation at durable open), `:3267-3420` (the validator), and the
    only post-open refresh call sites `:1187`, `:1879`, `:2456` (declarations
    and migrations) — none is a document mutation.
  - Probe `orphan_annotation_is_not_reported_by_get_ontology_mid_session`:

    ```text
    GET /ontology valid=true errors=[]; integrity valid=false orphans=[... node "n2"]
    status state=Ready last_error=None
    ```

    and probe `deleting_a_document_orphans_annotations_and_the_next_open_is_invalid`:

    ```text
    mid-session valid=true errors=[]
    after reopen valid=false errors=["annotation \"Ont_Person\" at node doc-1/n2 is orphaned: the node no longer exists"]
    post-reopen instance write: Err(Store(EngineUnavailable))
    ```

- **Spec conflict.** `ontology-surface-spec.md:906-908` ("Orphans are reported by
  `GET /ontology` and may be pruned by a later maintenance unit") and §6.5/C-6
  (`:938-944`, `:1173-1177`: "`valid:false` never reads `Ready`"). In the
  mid-session window the producer reads a **stale** validity bit; the data is
  inconsistent but the wire says `valid:true` / `Ready`. The "later maintenance
  unit" named by the spec has not landed.
- **User impact.** A routine document delete (or a rewrite that drops a node)
  silently disables ontology instance writes at the next boot; until then the
  status is dishonest. The shell has no call that can repair it.
- **Fix shape (unit, no code).** `A2-R1b`: on document delete/rewrite, either
  (a) cascade/prune the annotations whose identities disappear (the annotation is
  keyed by a graph identity; the identity is gone), recording the prune, or
  (b) refuse the mutation `409 doc_in_use` when an annotation is in the
  document, with a documented annotation-removal path, or (c) re-run the
  validator after the mutation and expose a prune/repair operator path. Whichever
  is chosen, make `GET /ontology`/status revalidate (or report orphans live), and
  add the test that the status never stays `Ready` while
  `ontology_integrity().valid` is false.

### H3 — A document rewrite can dangle a committed fact's citations and home node; the P-SM-4 gate covers only delete

- **Claim.** `updateDocument` deletes every `:N`/`:Edge` row of the document and
  recreates the supplied graph. Unlike `deleteDocument`, it has no fact gate. A
  committed fact whose citation or presented home node is a node the rewrite
  drops remains stored with that `(documentId,nodeId)`; the E1 read still returns
  it (the home **document** still exists, so the list join matches), the citation
  is not marked unresolved, and the consistency report (edge-based) cannot see
  it. A presented home node is required to resolve at create
  (`resolve_fact_home`), but nothing revalidates it on rewrite.
- **Evidence.** `src/relate/store.rs:4254-4262` (rewrite delete), `:5030-5067`
  (the delete gate that does apply), `:5359-5361` (the create-time home check),
  `:5506-5512` (the read join). Probe
  `document_rewrite_dangles_a_committed_facts_citations_and_home`:

  ```text
  nodes after rewrite=["n1"]
  fact=Fact { node_id: "n2", citations: [(doc-1, n2)], ... }
  ```

- **Spec conflict.** `4-3-facts-property-register.md:19-20` (P-SM-3 "citation
  grounding ≥ 1, never dangling"; P-SM-4 "no dangling citation is ever created")
  and `er-02-fact-lifecycle-review.md:116-134` (§7.1 option A: "no dangling home
  can be created; the normal paths cannot produce a dangling home"). A rewrite
  is a normal wire path. `gnosis.md:513-516` pins the minimum-citation invariant
  but only at write time; the read/consistency surfaces do not surface a
  fact-level dangling citation.
- **User impact.** `rag_impact`/citation consumers resolve a node that no longer
  exists; the home coordinate is misleading; the fact is invisible to any
  integrity check. The delete-document mitigation does not help (no delete is
  involved).
- **Fix shape (unit, no code).** `A2-R2`: gate `updateDocument` on the same
  fact-citation/home predicate as P-SM-4 (refuse with the identities), or
  reconcile the facts whose cited/home node disappeared (mark the citation
  unresolved, or drop/re-point with a recorded rule), and add a read-time
  or maintenance-surface check. Add the rewrite leg to the P-SM-4 register text
  and tests.

### M1 — The A1 shared `Ont_<type>` label over-enforces: a node-only constraint refuses relationship instances that declare no constraint (and the pre-write check crosses entities)

- **Claim.** The declaration-level collision is fixed (two entity-scoped
  registry names), but the native constraint is still one physical,
  schema-equivalent constraint on the shared label. Measured: declare `unique`
  for **node** `Person.email` only; create two **relationship** `Person`
  instances with the same `email` (no relationship constraint declared) — the
  second is refused by the native constraint named
  `ont_node_person_email_unique`. Separately, the pre-write uniqueness query
  (`check_ontology_constraints`) filters the declarations by entity but the
  Cypher query does **not** filter `v.entity`, so a node write is refused when a
  relationship row carries the value. This is the A1 caveat, but broader than the
  spec's residual wording: the rule declared for one entity is applied to the
  other **even when the other entity declares nothing**, and the pre-check also
  crosses entities (the measured leg below is the native one; the pre-check
  cross-entity is code-evident at `src/relate/store.rs:3217-3221`).
- **Evidence.** `src/ontology.rs:848-861` (entity-scoped name),
  `:908-925` (label-scoped compile); `src/relate/store.rs:3162-3166` (entity
  filter on declarations) versus `:3217-3221` (no entity filter in the label
  query). Probe
  `node_unique_over_enforces_undeclared_relationship_instances`:

  ```text
  relationship instance 0: Ok(...)
  relationship instance 1: Err(Store(ValidationError("ontology constraint \"ont_node_person_email_unique\" rejects a duplicate value")))
  ```

- **Spec conflict.** `ontology-surface-spec.md:668-703` (A1 amendment: "the one
  label-scoped native constraint is the atomic backstop that enforces the same
  rule for both entity kinds") and the residual at `:1358` (the shared label
  means a cross-entity duplicate is refused by the native backstop). The residual
  is stated for a *duplicate value across the two entities*; it does not state
  that a constraint declared for one entity governs the other's duplicates when
  the other declares nothing. §5.1's scope ("at most one instance of the type
  per value") is the declared entity, not the shared label.
- **Severity and the A1b question.** **MED.** This is conservative
  over-refusal, not corruption: a legal write is refused, and the refusal names
  the wrong-entity constraint. **Verdict: acceptable for v1 as a documented
  limitation only, never silently; A1b is not needed to fix the original name
  collision (that is fixed), but it is needed before the shell requires
  independent duplicate values for a same-named node/relationship pair, and it
  is recommended regardless because of M2.** The consumer appendix must state
  that a node/relationship pair sharing a name shares the property/value space.
  The clean A1b shape is entity-scoped annotation labels (`Ont_node_<type>` /
  `Ont_rel_<type>`); the minimum interim fix is to add `AND v.entity = $entity`
  to the pre-write query and to document the native cross-entity rule.
- **Fix shape (unit, no code).** `A2-R3`: entity-scope the annotation label (or
  at minimum the pre-check) and add the cross-entity matrix (node-only,
  relationship-only, both, neither) to the conformance/blind sets.

### M2 — Hard remove (M1) and rename (M2) of the entity that owns the one shared native constraint silently drop the *other* entity's native backstop, while its declaration remains served

- **Claim.** Because both entity kinds share `Ont_<type>`, relate creates one
  physical constraint for the schema-equivalent pair (the A1 residual). The
  hard-remove and rename paths drop the **from** entity's declarations only. If
  the removed/renamed entity is the one whose name owns the physical constraint,
  the physical constraint is gone; the same-named other entity's declaration
  remains in the registry and `GET /ontology`, naming a constraint that is not
  in `SHOW CONSTRAINTS`. The pre-write check still enforces that entity's rule
  on the single-threaded path, but the atomic native backstop is lost, and the
  registry claims an enforcement that no longer exists — the exact failure the
  §6.3 rename text refuses to permit ("serving a constraint whose native form was
  dropped would claim enforcement that no longer exists").
- **Evidence.** `src/relate/store.rs:1736-1750` (hard remove drops only
  `removed_constraints`), `:2286-2293` (rename drops only `from_constraints`).
  Probes `hard_remove_node_leaves_relationship_constraint_declared_but_not_native`
  and `renaming_the_physical_owner_also_drops_the_other_entitys_backstop`:

  ```text
  native before=[... "ont_node_person_email_unique" ...]
  native after=[... no ont_* ...]
  rel declared=[{"entity":"relationship","type":"Person","property":"email","kind":"unique","name":"ont_rel_person_email_unique",...}]

  # rename leg
  native after rename=[... no ont_* ...]
  constraints=[{"entity":"relationship", "name":"ont_rel_person_email_unique", ...}]
  ```

- **Spec conflict.** `ontology-surface-spec.md:869-875` (the rename's own rule
  that a served constraint must have a native form), `:1341` (the rename record),
  and the A1 residual at `:1358` (one native for two declarations; the tests
  "do not claim two native rows"). The migration paths do not handle the
  surviving entity.
- **User impact.** A same-named pair's surviving entity loses atomic uniqueness
  enforcement after the other is hard-removed or renamed; a concurrent duplicate
  can slip past the pre-check (the native backstop is the atomic layer). The
  registry/`SHOW CONSTRAINTS` disagreement is diagnosable but silent.
- **Fix shape (unit, no code).** `A2-R3` (with A1b) or a smaller
  `A2-R3a`: after dropping the physical constraint, re-create the surviving
  same-label entity's constraint under its own name (relate will then own that
  name), or fail the migration 409 unless the survivor is also removed. Add the
  measured `SHOW CONSTRAINTS` assertion to both M1 and M2.

### M3 — A fact's home document is checked for existence, not for membership in the fact's wiki

- **Claim.** `create_fact_inner` checks `doc_wiki_of(document_id)?.is_none()` and
  accepts any existing document, including one in another wiki. The fact is
  stored under wiki A with a home in wiki B; the E1 list returns it under A (the
  join is by `doc_id` only), `get_fact(A, key)` returns it, and the P-SM-4 home
  gate then blocks deleting B's document for a fact that is not visible in B's
  fact list.
- **Evidence.** `src/relate/store.rs:5336` (`require_wiki`), `:5359-5361` (only
  `is_none`), `:5506-5512` (the unscoped join). Probe
  `cross_wiki_home_document_is_accepted`:

  ```text
  cross-wiki home create: Ok(Fact { document_id: "doc-3" /* wiki B */, ... })
  ```

- **Spec conflict.** `4-3-facts-property-register.md:17` (P-SM-1 facts are
  wiki-scoped) and the generator note at `:32` ("a fact under `A` whose
  `document_id` belongs to `B` is **not** a valid input") — the input is
  accepted. `er-01-fact-write-review.md:59-64` requires the home to exist; it
  does not say the same wiki, so this is a **contract gap** as much as an
  implementation gap.
- **User impact.** A fact can be homed in a document the owning wiki cannot see;
  a foreign wiki's document delete is blocked by an invisible fact; the
  consumer's `cross_wiki` signal covers citations, not the home.
- **Fix shape (unit, no code).** `A2-R4`: require `doc_wiki_of(home) ==
  Some(wiki_id)` (400 `validation_error`, or a dedicated class), update the
  ER-01W/§14.8 contract, and test both the same-wiki accept and cross-wiki
  refusal.

**CLOSED — B2 (2026-12-18, `feat/fact-write-hardening`).** `create_fact_inner`
now matches `doc_wiki_of(document_id)` against `wiki_id`: a missing document
stays the landed `DocumentNotFound`, a document of another wiki is `400
validation_error` ("fact home document does not belong to the fact's wiki"), and
a same-wiki home — including a presented `nodeId` inside it — is accepted. The
store is the one site, so the in-process and wire creates agree. The re-home
route (A3) can only name a node inside the fact's **existing** home document, so
it cannot cross a wiki. Tests: `tests/a2_fact_hardening.rs`
`cross_wiki_home_is_refused_on_create` (lib + wire, cursor unmoved) plus the
same-wiki accepts in the other cells. Contracts moved: ER-01W §2/§3, §14.8
clause 1, §14.9 clause 1 (dated markers).

### M4 — Post-commit store reads/propagation can turn a committed fact mutation into a token-less refusal

- **Claim.** The fact create calls `get_fact` **after** the transaction commits
  (`create_fact_inner`); the update calls `propagate_fact_staleness`,
  `mark_communities_stale` and a final `get_fact` **after** its commit; the
  delete calls `mark_communities_stale` (and returns its pre-commit projection)
  after its commit. The bin handlers also re-read the citation wikis
  (`fact_view_of`) after the store returns. If any of those post-commit reads
  fails (a fenced/Storage fault, a bad hand-edited row), the route returns a
  refusal with **no token** even though the fact, its change row and the cursor
  move are already durable. The client cannot distinguish "nothing landed" from
  "landed, response lost"; a retry re-applies the update or gets a 409.
- **Evidence.** `src/relate/store.rs:5454` (create's post-commit `get_fact`),
  `:5669-5678` (commit, then propagation, then `get_fact`),
  `:5885-5891` (commit, then community staleness); `src/bin/gnosis_server.rs:1401`,
  `:1499`, `:1543` (`fact_view_of` after the store call). **UNVERIFIED by fault
  injection** (no seam forces a post-commit read failure), but the call order is
  explicit.
- **Spec conflict.** `ontology-surface-spec.md:398-401` and
  `engine-wire-contract.md:1558`/`:1563` (**"a 503 `persistence_unavailable` on a
  mutating request means NOTHING LANDED"**, the previous revision intact,
  safe-to-retry) plus `:2310,2355` ("no refusal carries a token"; the change row
  and the token are the mutation's commit).
- **User impact.** Under a storage/read fault the shell loses the token and
  cannot reconcile; the consistency propagation may be skipped while the value
  is committed.
- **Fix shape (unit, no code).** `A2-R5`: build the response from the
  just-committed in-transaction data (or the store's returned fact and a
  pre-resolved citation map), make a post-commit propagation failure a recorded
  status/degraded cause rather than a failed mutation, and add a
  fault-injection seam/test for "commit succeeded, response read failed".

**CLOSED — B2 (2026-12-18, `feat/fact-write-hardening`).** Exactly what moved:
create returns a `Fact` constructed from the values it just wrote (no
post-commit `get_fact`); update and delete run `propagate_fact_staleness` and
`mark_communities_stale` through new `*_on` forms **inside** the mutation's
transaction, and update returns its constructed projection (no post-commit
read); both wire dispatchers (`src/bin/gnosis_server.rs` and `src/relate/wire.rs`)
resolve the citation-wiki map **before** the commit (delete pre-reads the fact
for its citations) and project purely. A one-shot `#[doc(hidden)]`
`force_empty_citation_wikis_for_test` seam pins the degraded case: the mutation
commits and the token is returned with `wiki_id:null`, never a token-less
refusal. Test: `absent_citation_wikis_project_null_and_still_carry_the_token`
(create/update/delete). No status/degraded-cause path was needed because the
propagation is now pre-commit and the projection is infallible.

### L1 — A presented `precondition: "0"` matches the lib-only-write sentinel

- **Claim.** The plain in-process create/update/merge paths store `last_seq = 0`
  to mark "no change row". A `precondition` of `0` is compared to that stored
  value and matches, so a wire update/delete applies. No *real* token is `0`
  (the change counter starts at 1), so this is not a stale-token bypass; it is a
  magic always-match footgun: `0` is a legal wire value that means "match a write
  the feed cannot show".
- **Evidence.** `src/relate/store.rs:5367`, `:5745` (plain update sentinel),
  `:5790-5810` (`fact_last_seq_on` returns `Some(0)`), `src/wire/graph.rs:352-358`
  (decimal parse accepts `0`). Probe
  `sentinel_zero_precondition_matches_a_lib_only_write`:

  ```text
  precondition 0 on a lib-only fact: Ok((Fact { value: "v2", ... }, 1))
  ```

- **Spec conflict.** `er-02-fact-lifecycle-review.md:187-197` (the sentinel is
  "so an outstanding wire token can never be satisfied by a write the feed
  cannot show") — true for real tokens, but the sentinel is still a presentable
  value. `engine-wire-contract.md:2355` says the precondition is compared to
  `last_seq`; it does not say `0` is special.
- **User impact.** An operator/consumer can accidentally update a fact whose
  latest write has no feed row by presenting `0`; the response then has a token
  and the next precondition works normally.
- **Fix shape (unit, no code).** `A2-R7`: treat a presented `0` as
  "no precondition" (or refuse it 400), and pin it in the conformance cells.

**CLOSED — B2 (2026-12-18, `feat/fact-write-hardening`).** Chosen behaviour:
**refuse it, `400 validation_error`** — "precondition must be a positive commit
token". `0` is never a wire token (the change counter starts at 1), so an
"absent" reading would silently drop a guard the caller did present; a positive
token is the only match against `last_seq`. The refusal is enforced at both the
wire parse (`parse_precondition`) and the store boundary
(`update_fact_changed`/`delete_fact`, `Some(0)`), so the lib-only sentinel can
never be satisfied by a presented precondition. A non-numeric value keeps the
landed `validation_error`. Test:
`precondition_zero_is_a_positive_token_validation_error` (both mutations, both
layers, nothing written, no token). Contract: §14.9 clause 4.

### L2 — `GET /ontology/instances?page=<u64::MAX>` wraps the `SKIP` parameter and returns 502 instead of the empty page

- **Claim.** The store computes `(page - 1).saturating_mul(page_size) as i64` and
  passes it as `SKIP`; at `page = u64::MAX` the `i64` cast is negative, and relate
  refuses with `NegativeIntegerArgument: SKIP/LIMIT must be non-negative`. The
  store maps that to an execution error (502), while the `listDocuments`
  precedent computes the offset in Rust and returns the empty page.
- **Evidence.** `src/relate/store.rs:2963-2967`; the precedent
  `:4582-4583`. Probe `ontology_instance_page_at_u64_max_is_not_an_engine_error`:

  ```text
  u64::MAX page: Err(Relate(Execution("NegativeIntegerArgument: SKIP/LIMIT must be non-negative")))
  ```

- **Spec conflict.** `ontology-surface-spec.md:336-345` (the page/pageSize bounds
  are the `listDocuments` precedent, whose page predicate admits any `page >= 1`
  and whose behavior is a total page, not an engine error) and `:470`
  (the route-27 page shape: `{items,total,page,pageSize}`).
- **User impact.** An authenticated client with an overflowed/garbage page gets
  a 502 and an engine-error log rather than an empty page; a consumer's error
  handling treats the route as unavailable.
- **Fix shape (unit, no code).** `A2-R7`: compute the offset in Rust as
  `list_documents` does, or clamp/reject the page before the query; add the
  boundary cell.

**CLOSED — B3 (2026-12-18, `feat/a2-low-sweep`).** `list_ontology_instances`
computes the offset in Rust (`(page - 1).saturating_mul(page_size)`) and returns
the **empty page with the real `total`** when it is past the set; the in-range
`SKIP` is `i64::try_from(start)` and can never be negative. The `page >= 1` /
`page_size 1..=100` validation is unchanged and no wire byte moves. Tests:
`instance_page_at_u64_max_is_the_empty_page_not_an_engine_error`
(`tests/ontology_surface_conformance.rs`, also exercises `listDocuments`,
`listFacts`, `listWikiNodes` and `listWikiEdges` at `u64::MAX`) and the live route
`live_instance_page_at_u64_max_is_200_and_empty`
(`tests/ontology_live.rs`: **200**, `total:1`, `items:[]`). Before: a 502
`NegativeIntegerArgument: SKIP/LIMIT must be non-negative`.

### L3 — The new §14.9 appendix names the wrong delete-gate code: `document_in_use` vs the landed `doc_in_use`

- **Claim.** `engine-wire-contract.md:2356` (ER-02 W4 clause 5) says
  `deleteDocument` refuses **409 `document_in_use`**. The §11 map
  (`:945`, `:1541`) and the code (`src/wire/error.rs:31`) say **`doc_in_use`**.
  The server renders `e.wire_code()` (`src/server.rs:19-55`), so the actual wire
  code is `doc_in_use`; a consumer that branches on the appendix's code never
  matches.
- **Evidence.** The three cited lines above; no code path emits
  `document_in_use`.
- **Spec conflict.** Internal: the new appendix contradicts the §11 table it
  cites. The §11 table is the spelling authority.
- **User impact.** A shell that treats `document_in_use` as the mitigation signal
  will not recognize the refusal and may retry into the same gate.
- **Fix shape (unit, no code).** `A2-R6`: correct the appendix to `doc_in_use`
  (a dated amendment), and add a contract test that the rendered code is the
  §11 code, not the prose spelling.

**CLOSED — B3 (2026-12-18, `feat/a2-low-sweep`).** §14.9 clause 5 now reads
**`doc_in_use`** with a dated correction that keeps the old word as the record.
The landed spelling is the §11 row (`src/wire/error.rs:31`,
`code_table()`/`from_wire` at `:78`/`:139`) and `src/server.rs:55` renders
`e.wire_code()`, so the wire code is `doc_in_use`; no path emitted
`document_in_use`. The existing rendered-code cells already pin it
(`tests/wire_conformance.rs`, `tests/gnosis_server_conformance.rs`,
`tests/er02_fact_lifecycle.rs`).

### L4 — The ER-01W decision record still names `document_not_found`, which the landed contract does not have

- **Claim.** `er-01-fact-write-review.md:59-64` and `:121` (decision 3) say the
  missing home document is **404 `document_not_found`**. The landed §14.8
  clause 4 (`engine-wire-contract.md:2311`) and the code (`src/wire/error.rs:25`)
  render **`not_found`** for `DocumentNotFound`; the ER-01 read's
  `fact_not_found` is a distinct 404. §10.1 of the same review already records
  the `not_found` outcome, so the decision table is stale relative to its own
  landed section.
- **Evidence.** The cited review lines versus §10.1 and the contract/code lines.
- **Spec conflict.** Internal doc staleness; the final contract is correct.
- **User impact.** A consumer coding from the gate-1 decision table expects a
  code that will never appear.
- **Fix shape (unit, no code).** `A2-R6`: a dated amendment in the review's
  decision table pointing at §10.1/§14.8.

**CLOSED — B3 (2026-12-18, `feat/a2-low-sweep`).** The decision table and the
recommended shape now read **404 `not_found`** for a missing home document, with
a dated **L4 correction** that keeps the old `document_not_found` word as the
record; they point at §10.1 and `engine-wire-contract.md` §14.8 clause 1. The
ER-01 read's missing fact stays the distinct **`fact_not_found`**. No code or
contract byte moved.

### L5 — A pre-A1 single-entity declaration never reconciles its legacy name (the served name stays type-scoped)

- **Claim.** A pre-A1 store with only a node `Person.email.unique` keeps
  `ont_person_email_unique` in its registry natively and in `GET /ontology`. A
  same-natural-key redeclaration hits the `Unchanged` early return before the
  legacy-reconciliation block, so only declaring the *other* entity's
  same-schema constraint triggers the drop/recreate/rename. The A1 close-out's
  "the registry declaration and its `add` version entry carry
  `ont_<entity>_...`" (`ontology-surface-spec.md:1353-1354`) is therefore
  overbroad for an un-redeclared legacy store; the spec's own residual sentence
  (`:1354`) does cover it, but the served name can stay legacy indefinitely (and
  when the reconciliation *does* run, the log keeps the old name — see L6).
- **Evidence.** `src/relate/store.rs:1312-1318` (early `Unchanged`),
  `:1340-1371` (reconciliation only after the duplicate check).
- **Spec conflict.** §5.3's A1 amendment (`:690-704`) and the close-out (`:1354`).
- **User impact.** A consumer keying on the entity-scoped name cannot find the
  legacy declaration; and if it is later reconciled, the log still carries the
  old name (see L6).
- **Fix shape (unit, no code).** `A2-R6`: reconcile on the identical
  redeclaration too (a name-only update with its own log entry), or state the
  residual explicitly in the consumer appendix.

### L6 — The wire version log does not identify the type for property/constraint entries, and the A1 owner rename is not logged

- **Claim.** A property entry is `{version, op:"add", entity:"node", name:"email",
  ...}` and a constraint entry's `name` is the compiled constraint name
  (`ont_node_person_email_unique`). Neither carries the `type` (nor the
  property/kind), so a consumer polling `versions` cannot tell an `email`
  property change on `Person` from `Company`, or map a compiled constraint name
  back to its type without the current declaration. The A1 legacy reconciliation
  updates the owning declaration's `name` (`store.rs:1369`) without appending a
  version entry, so the log and the registry diverge.
- **Evidence.** `src/ontology.rs:175-184` (the entry shape),
  `src/relate/store.rs:848-855`, `:1102-1109`, `:1388-1395` (the three entry
  writers), `:1369` (the un-logged A1 name update).
- **Spec conflict.** `ontology-surface-spec.md:763-768` (the log shape) and
  §3.7's "versions (the append-only log)" (`:482-483`); the spec does not say
  whether `name` is the natural-key term or the compiled name, and the
  implementation differs by declaration kind.
- **User impact.** A shell caching by the version log cannot invalidate the
  right type; a "what changed" audit cannot reconstruct the registry.
- **Fix shape (unit, no code).** `A2-R6`: add `type` (and, for constraints,
  `property`/`kind`) to the entry, or make `name` the natural-key term and put
  the compiled name in a separate field; record the A1 owner-name change (a log
  entry, or an explicit contract note that the log is not a replay journal); pin
  the shape in a conformance cell.

### L7 — Concurrency claims are partly untested and partly inconsistent with the idempotency rule

- **Claim.** All declarations/migrations take `ontology_lock`, but
  `assign_ontology_instance` does **not**: its type/property/constraint snapshot
  and pre-check run outside the write transaction, and a concurrent declaration
  (or a store-level hard remove/rename) can invalidate the assumptions while the
  instance MERGE commits. The resulting inconsistency is not revalidated until
  the next declaration/open. Separately, the spec's R8 named test
  `concurrent_declarations_one_wins_one_409` is absent, and as written it
  contradicts §3.4: under `ontology_lock` a second *identical* declaration sees
  the identical content and returns **200 `applied:false`**, not 409; two
  *different* contents for the same wire key are not reachable (the hash is
  derived from the key), so the 409 branch is only reachable through the test
  seed.
- **Evidence.** `src/relate/store.rs:780`, `:1019`, `:1222`, `:1493`, `:1648`,
  `:1945` (declaration/migration locks) versus `:2655` (no lock on the instance
  write); the absent test (no `concurrent_declarations` match in `tests/`); the
  `Unchanged` branch at `:1312-1318`/`:1075-1087`.
- **Spec conflict.** `ontology-surface-spec.md:398-404` (concurrent declarations:
  one wins, the other 409, the retry resolves to the no-op) versus §3.4's
  same-content no-op; R8 at `:1116`.
- **User impact.** A declaration racing an instance write can leave an
  undetected invalid annotation until a later refresh; the R8 risk has no test
  witness.
- **Fix shape (unit, no code).** `A2-R6/R7`: take the ontology lock (or
  revalidate after the instance commit) for the instance write, add the
  concurrency test (two declarations, declaration vs instance, update vs delete),
  and amend §3.4's concurrent-declaration sentence to the idempotent outcome.
  **UNVERIFIED** as a live race (no deterministic interleaving was driven).

**CLOSED — B3 (2026-12-18, `feat/a2-low-sweep`).** `assign_ontology_instance`
now takes the same `ontology_lock` as the declaration/migration writers, so its
type/property snapshot, pre-check and `MERGE` cannot race a declaration (and two
concurrent writes for one identity converge to one row). This changes no
single-writer behaviour, route shape or token. Four tests in
`tests/a2_fact_hardening.rs`: `concurrent_identical_declarations_are_one_apply_and_one_noop`
(one applied + one `Unchanged`/409, one version), `concurrent_instance_writes_leave_one_row_with_distinct_tokens`
(one annotation row, distinct tokens, one writer's value),
`concurrent_updates_same_precondition_one_winner_and_no_lost_update` (one 200,
one 409; the winner's value **and** re-homed `nodeId` land together; exactly one
change row) and `concurrent_update_and_delete_same_precondition_one_winner`
(one lifecycle row; the loser is 409/not-found; the final fact is the winner's
or absent). §3.4's concurrent-declaration sentence is corrected in place: under
the lock two identical declarations are **200 `applied:false`**, not 409.

### L8 — Boot validation is an O(annotations) per-row scan; the cost is unmeasured

- **Claim.** `collect_ontology_validation_errors` iterates every `Ont_*` label
  and, for each row, calls `node_exists`/`edge_identity_exists` (each opens a
  new connection and runs one query), plus a `keys(v)` projection. Every durable
  open runs it
  (`open_path` → `validate_ontology_registry`). No bench or stated ceiling exists
  for the boot leg; the E1/E2 benches cover the fact scan, not this.
- **Evidence.** `src/relate/store.rs:3295-3420`, `:3391`, `:3408`, `:535`.
- **Spec conflict.** `ontology-surface-spec.md:896-901` requires the validation
  at the durable open but states no cost; the R6/performance discipline
  (`:1114`) covers the document write and typed reads, not the boot validator.
- **User impact.** A large annotated store may pay a large open-time N+1 before
  the server binds; the operator sees a slow boot, not a bound.
- **Fix shape (unit, no code).** `A2-R7`: measure a 1k/10k annotation boot (the
  E1 bench discipline), set a ceiling, and batch the identity existence check
  (`IN $ids` / a join) if it is material. **UNVERIFIED** (not measured).

**CLOSED — B3 (2026-12-18, `feat/a2-low-sweep`).** Bench
`ontology_boot_validation_bench_1k_and_10k`
(`tests/ontology_surface_conformance.rs`, `#[ignore]`; durable `open_path`,
`debug = 1`, 7 GiB box, `CARGO_BUILD_JOBS=2`, `--test-threads=1`). A same-node,
zero-annotation control is opened the same way, so the printed delta is the
§6.4 validation leg:

| Annotations | Control boot | Annotated boot | Validation delta |
| --- | --- | --- | --- |
| ~1,000 | 291.7 ms | 15.96 s | **15.67 s** |
| ~10,000 | 2.45 s | 1112.19 s | **1109.75 s (18.5 min)** |

**The measurement was pathological** (a pre-bind N+1: one new connection and one
query per annotation), so the fix shape's conditional batching landed:
`collect_ontology_validation_errors` collects each label's identity keys and runs
**one** `MATCH (n:N) WHERE n.doc_id IN $docs` / **one** `MATCH (e:Edge) WHERE
e.src_doc IN $docs AND e.tgt_doc IN $docs` lookup, checking the per-row membership
in memory. The error set, its wording and its order are unchanged (same rows,
same `errors` strings). Re-measured on the same fixture/profile:

| Annotations | Control boot | Annotated boot | Validation delta |
| --- | --- | --- | --- |
| ~1,000 | 317.0 ms | 486.8 ms | **169.8 ms** |
| ~10,000 | 2.87 s | 5.04 s | **2.17 s** |

**Stated budget (reference box, `debug = 1`):** the validation delta is
**≤ 250 ms at 1k** and **≤ 5 s at 10k** annotations; the measured values sit
inside both (0.17 s / 2.17 s). A store whose 10k delta exceeds 5 s is the trigger
for a further join/`UNWIND`-batch change, not a silent slow boot. No behaviour
change: `ontology_boot_validation_bench_1k_and_10k` is ignored by default; the
existing orphan/validity cells are the correctness pins.

### L9 — The fact write path resolves each citation with its own `node_exists` connection/query, before dedup

- **Claim.** `create_fact_inner` and `validate_fact_update` loop over the raw
  citation list and call `node_exists` per citation; each call opens a new
  connection and runs one `MATCH`. The dedup happens **after** the create's loop
  (`dedup(citations)`), so duplicate citations are checked repeatedly. The read
  path was batched by E2; the write path was not. No wall-clock has been measured
  for a high-citation fact.
- **Evidence.** `src/relate/store.rs:5347-5353` (the create loop),
  `:5368` (the dedup after it), `:5694-5699` (the update loop), `:9185-9196`
  (`node_exists` opens a connection).
- **Spec conflict.** No stated ceiling; the ER-01W/ER-02 write contracts require
  every citation to resolve but do not bound the cost. The E2 batching review
  (`er-01-fact-read-surface-review.md` §13) covers the read projection only.
- **User impact.** A fact with hundreds of citations pays hundreds of
  connections/queries on create/update; a retry repeats them. No correctness
  impact.
- **Fix shape (unit, no code).** `A2-R7`: dedup before resolution and use one
  `IN $docs`/`UNWIND` existence query (the E2 shape), with a measured 1k-citation
  write bench and a stated ceiling. **UNVERIFIED** (not measured).

**CLOSED — B2 (2026-12-18, `feat/fact-write-hardening`).** `resolve_citations`
dedups first (`dedup`) and resolves the unique set in **one** connection/query:

```text
MATCH (n:N) WHERE n.doc_id IN $docs
RETURN n.doc_id AS doc, n.node_id AS node
```

`$docs` is the deduped citation array's distinct documents; the unique
`(doc, node)` pairs are filtered against that one result set in memory
(`HashSet`), so a missing citation is still the landed `validation_error`; the
deduped array is both the stored citation list and the write's input. Create,
both update paths, and `proposeCandidateFact` use it. **Measured 1k-citation create** (1,000 unique
nodes, every citation presented twice + one extra = 2,001 raw pairs), same
7 GiB box, same `debug=1` profile, same fixture: **BEFORE (`6cb937a`) 37.55 s**
(1,000 per-citation `node_exists` connection/query round-trips), **AFTER (B2)
0.081 s** (one `IN $docs` lookup + an in-memory pair filter) — **~463×**; a
1-citation control create on the baseline was 35 ms, i.e. the fixed overhead is
unchanged and the delta is the N+1 itself. No correctness change; the ceiling is
now one lookup per write, independent of the citation count. Test:
`citation_resolution_dedups_before_one_batched_lookup` (also pins the proposal
path).

## 3. Blind-greens / PBT gap

### 3.1 What does not exist

- **No blind set** for the ontology or fact surfaces: the only `blind_*` targets
  are A1 provenance, A2 override/auth, CRUD, P2, provider capability, SSE, and
  U2. `tests/blind_a2_override_routes_greens.rs` touches the A2 *route counts*,
  not the ontology semantics; `tests/blind_auth_transport_greens.rs` touches the
  token/census rows. There is no `blind_ontology_*`, `blind_er01_*`,
  `blind_er02_*`, or wire-level blind set for these six/three routes.
- **No property register** for either surface: `docs/specs/` has no
  `ontology-property-register.md`, `er-01-property-register.md`, or
  `er-02-property-register.md`; `4-3-facts-property-register.md` predicates the
  pre-E1 in-process facts, not the wire reads/writes, the `last_seq`
  precondition, or the ontology.
- **No executed property layer** (`props_ontology.rs`, `props_er01.rs`,
  `props_er02.rs`); `props_facts.rs` does not know the E1/W1/W2–W4 shapes.
- **No named concurrency test** (`concurrent_declarations_one_wins_one_409` is
  in the risk table but absent), and no fault-injection test for a post-commit
  projection failure.
- The existing suites are strong conformance tests (56 + 16 + 19 cells) but
  they are not a blind/property layer: several of the HIGH findings above are
  exactly the "normal path" interactions a blind set would generate (rewrite ×
  fact, delete × annotation, declaration-required × existing instance).

### 3.2 Candidate invariants (for the register/blind set, not tests)

**Ontology — registry and read**

1. `GET /ontology` has the exact §3.1 key set; `counts` counts custom entries
   only; `builtins` is verbatim; `registrySchemaVersion` is the store's 1/2;
   `version` is monotonic and never moves on a read or a no-op.
2. The version log is ≤ 256, `op ∈ {add,tombstone}`, one entry per accepted
   declaration, none on a no-op, and every entry identifies its declaration
   (entity + type + name/compiled name) without consulting the current registry.
3. Same natural key + same content ⇒ 200 `{applied:false}` with no
   `resultVersion`/`commitToken`/version bump; changed content ⇒ 409 with no
   token; no `/changes` frame for any ontology mutation.
4. Names are total over the grammar: ASCII start/case/length boundaries,
   empty/whitespace/unicode, reserved labels/kinds/constraints/indexes, and the
   annotation-label prefix; a reserved/grammar refusal writes nothing.
5. A refused declaration (grammar, reserved, unknown type/property, list under
   unique/key, §5.6 existing-data) writes no registry byte, no native schema, no
   version.
6. Every applied declaration's `commitToken` is a decimal transaction bookmark
   and advances; an instance write's token advances per call (at-least-once).

**Ontology — types, properties, instances**

7. The eight §4.1 value types round-trip; nulls, nested lists, mixed lists,
   NaN/∞ floats and list nulls are 400; `list<float>` accepts an int while
   `list<int>` refuses a float; a default type-checks.
8. The instance write validates in the §4.4 order; a refusal writes no
   annotation and returns no token; required/default semantics are total;
   undeclared columns are ignored on read and flagged on the integrity report.
9. The read projects every declared key (`null` when absent), uses
   `{items,total,page,pageSize}`, and answers a `page` at the `u64` boundary with
   the empty page (never a 502).
10. A node identity is `(documentId,nodeId)`; an edge identity is the six-term
    `edgeKey`; an entity/identity mismatch is 400; an unknown edge kind/term
    count is 400.
11. An annotation survives a rewrite **if its identity survives**; if the
    identity disappears it is either pruned with a record or reported by
    `GET /ontology`/the status (the chosen rule), never silently left to
    invalidate the next open.
12. The status key is `{version,valid,counts}`, is required, never invents a
    count/version, and is `Degraded` with the fixed sentence whenever
    `valid:false` — including immediately after a document mutation that
    orphaned an annotation.

**Ontology — constraints and migrations**

13. `unique`/`exists`/`key` are scalar-only; `exists` may apply to a list;
    declaration-time validation covers existing instances; the native backstop
    and the deterministic 400 agree.
14. The reserved seven are never drop targets; there is no drop/rename route;
    exactly one DDL drop site exists; a migration never touches the seven.
15. A1: the compiled name is entity-scoped; the same-entity case collision is
    409; a legacy type-scoped declaration is reconciled (natively and in the
    registry/log); the cross-entity over-enforcement is the documented residual,
    and a hard remove/rename of the physical owner does not leave the surviving
    entity's declaration claiming a native form that is gone.
16. Tombstone blocks new instances but keeps reads/status; hard remove refuses
    with instances, drops first, bumps 1→2 (2→2 later), records durably and
    repeatedly no-ops; a refusal writes nothing; `GET /ontology` serves the
    moved format/counts/log.

**Facts — reads**

17. P-SM-1: facts are wiki-scoped **and their home document is in that wiki**;
    a cross-wiki home is refused or explicitly marked.
18. P-SM-2: `(wiki,fact_key)` is unique; a concurrent create yields one fact and
    one conflict, no silent duplicate.
19. P-SM-3: ≥ 1 citation, every citation resolves at write time, duplicates
    deduped, update replaces (not appends), and a later rewrite/delete cannot
    leave a committed citation dangling without a signal.
20. P-SM-4: a fact that cites **or homes** in `D` blocks deleting `D`; the fact
    delete is the mitigation; the rewrite path is covered by the same rule or a
    reconciliation.
21. P-SM-5: every fact operation on a ghost wiki is `WikiNotFound` and commits
    nothing.
22. P-IM-1: blank/whitespace `factKey`/`value` are rejected; the key is a URL
    path segment (a client must percent-encode; the encoded form round-trips).
23. P-TP-1: the key is immutable, `updated_at` is non-decreasing, values and
    citations are verbatim, and the home coordinate is preserved.
24. P-TP-2: page-walking is lossless/exhaustive/deterministic; `page_size` is
    1..=100; the snapshot cursor restarts at page 1 on a changed commit; there
    is no `resync_required`; a `u64` page is total.
25. The E1 projection: a citation's `wiki_id` is the cited document's wiki,
    `cross_wiki` is `wiki_id != scoped`, a missing cited document is
    `wiki_id:null`/`cross_wiki:false` (never dropped), and the batched lookup
    equals the per-citation answer.

**Facts — writes/lifecycle**

26. W1: create's token == the `create_fact` row's `seq` == the feed cursor; the
    row's wiki/nodeIds are the home; the response is the E1 view; a duplicate is
    409 with no token; the eight refusals are the pinned statuses with no token;
    a forced commit failure leaves no fact and no row.
27. W2: a presented home node must resolve inside the home document (unknown or
    other-document is 400, nothing written); absent ⇒ the derived
    `fact-<key>`; the change row names the actual home.
28. W3: update replaces values/citations, keeps the key, never decreases
    `updated_at`, writes `last_seq` and the `update_fact` row in one commit;
    a stale precondition is 409 with nothing written; a non-decimal precondition
    is 400.
29. W4: delete returns the retired view, writes `delete_fact` in the same commit,
    a second delete is 404, a reference flips BROKEN/STALE and is kept, the home
    gate lifts after the delete; a forced failure/precondition mismatch writes
    nothing.
30. A post-commit fault (projection read, staleness propagation) never makes a
    committed mutation indistinguishable from "nothing landed": the token/result
    remains recoverable, or the fault is a separate degraded cause.

**Cross-cutting**

31. All new routes require the bearer token (401 on every one), and no policy
    authority is checked engine-side.
32. The route bijection is 33 rows, router 30 registrations, 29 paths, wire codes
    24, `StoreError` 24, `ENGINE_ENDPOINTS` 11, and the closed `/changes` kind set
    21; no pre-growth row moves.
33. Concurrency: two declarations, declaration × instance write, update × delete,
    fact create × document delete, and the precondition race each have a defined
    winner/loser and no partial row.

The register should split these into ≤ 8 rows per surface (the PBT-gate rule) and
give each a strategy id + generator-coverage note. The blind set should be
black-box over the spawned wire (no `seed_*`/`fail_next_commit`), while the
property layer can use the public store API for the deep invariants.

## 4. What held

These adversarial attempts did **not** break the surface:

- **A1's declaration-level fix.** A node and a relationship type of the same
  name now land two registry declarations with `ont_node_…`/`ont_rel_…` names;
  the old type-scoped collision is gone (`node_and_relationship_same_name_*`,
  all green in the 56). The legacy reconciliation (other entity declares) drops
  the legacy native name, recreates under an entity-scoped name, and enforces
  (`legacy_type_scoped_constraint_is_reconciled_on_declaration`).
- **Rename refusal set.** The probe that tried to rename an optional `email`
  source onto a required `email` target was **refused** with the required-property
  sentence (the code does count the missing rows after the declaration check);
  identity conflicts 409, reserved targets and self-renames 400, the record
  survives a reopen, repeated renames no-op.
- **Grammar/native name at the boundary.** A 64-char type + 63-char property
  compiles a 145-char constraint name and lands; relate accepts it
  (`compiled_constraint_name_at_the_grammar_limit_lands`).
- **Reserved/grammar matrix.** Empty/whitespace, lowercase type, underscore,
  over-length, non-ASCII, reserved labels/kinds/constraints/indexes, the seven
  and the route/code counts all refuse or hold (`reserved_set_matches_the_tree`,
  `reserved_kind_name_is_refused`, `reserved_constraint_name_is_refused`,
  `reserved_seven_are_never_droppable`).
- **Idempotency/conflict.** Identical redeclaration ⇒ 200 `applied:false`, no
  token, no version bump; changed definition ⇒ 409; no `/changes` frame; the
  six ontology handlers (and the fact handlers) render the closed decode codes
  (`ontology_wire_conformance`, `ontology_live`).
- **Constraint semantics.** `unique`/`exists`/`key` enforce, list-under-unique
  is 400, the declaration-time existing-data check is 400, the no-op/409 matrix
  holds, and there is no drop route.
- **Fact token/row machinery.** The create/update/delete tokens equal the change
  row's `seq` and the feed cursor; a forced commit failure leaves no fact and no
  row; a refusal carries no token; duplicates are 409; `fact_not_found` is
  distinct from `not_found` (`er01_fact_write_surface`, `er02_fact_lifecycle`).
- **Preconditions.** A stale token is 409 with the fact, the cursor and the feed
  unmoved; the update's `last_seq` and `updated_at` behave; the delete's retired
  view and second-delete 404 hold.
- **P-SM-4 lifecycle.** A citing fact blocks the document delete; a home-only
  fact blocks it; deleting the fact lifts it; deleting a referenced fact keeps
  the edge and flips it BROKEN/STALE (`er02` cells 12–14).
- **E1 reads.** Home/reverse/state filters AND, cross-wiki citations are marked,
  a missing cited doc is `null`/false, the snapshot cursor restarts on a commit
  change with no `resync_required`, page bounds refuse, and unknown
  wiki/fact/malformed filters are the pinned classes (`er01` 19 cells).
- **Cross-wiki citations** are batched correctly (E2's cell).
- **Auth/transport.** All new routes 401 without the token; the status route
  stays exempt; `caller` is a presence check only.
- **Fact keys as path segments.** The store accepts arbitrary keys; a key with a
  slash is addressable as `%2F` on both the read and the update/delete routes
  (`GET /wikis/w/facts/a%2Fb` 200; `POST /graph/facts/a%2Fb/update` 200). The bare
  `/` form is a route 404 — standard URL semantics, not an engine asymmetry.
  The contract should still say "the key is a path segment; percent-encode it"
  (a documentation note, not a finding).
- **Status key/counts/precedence in the fresh case.** `GET /engine/status` keeps
  its key set + `ontology`, the empty registry projects zeros, and
  `valid:false` (when the validator has run) never reads Ready; the four
  literals' precedence is ontology > width > unusable > unreachable
  (`status_reports_ontology_version_and_counts`,
  `status_is_never_ready_on_an_invalid_registry`).
- **Census/bijection.** 33 rows / 30 registrations / 29 paths / 24 codes / 21
  change kinds / 11 `ENGINE_ENDPOINTS`; the ontology rows are appended and the
  six handlers are distinct (`route_bijection_appends_six_rows`, the live
  registrations cell).
- **No leftover process**: the live cells' `ServerGuard` kills/waits; the manual
  probe used a `trap` and left no `gnosis-server`.

## 5. Recommended next units, in order

1. **A2-R1 — `ONTOLOGY-INTEGRITY-REPAIR` (HIGH, H1+H2).** Pre-validate
   `required:true` property declarations against existing instances (400 with
   identities, the `validate_constraint_against_existing` shape); choose and land
   the orphan rule for document delete/rewrite (prune with a record, or refuse
   with a documented annotation-removal path, or revalidate + expose a prune
   path), and make `GET /ontology`/the status reflect an invalid registry
   immediately. Tests: required-over-existing refuses, delete/rewrite ×
   annotation, status never Ready while `ontology_integrity().valid` is false.
2. **A2-R2 — `FACT-REWRITE-INTEGRITY` (HIGH, H3).** Extend the P-SM-4 predicate
   to `updateDocument` (or reconcile the citations/home whose node disappeared
   and surface it), amend the register's P-SM-4 text to "cites, homes, or is
   dropped by a rewrite", and add the rewrite leg to the lifecycle cell.
3. **A2-R3 — `ONTOLOGY-A1b` (MED, M1+M2).** Entity-scope the annotation label
   (`Ont_node_<type>` / `Ont_rel_<type>`) and migrate, or at minimum reconcile
   the surviving entity's native constraint after a hard remove/rename and add
   `AND v.entity = $entity` to the pre-write query. Record the cross-entity
   over-refusal in the consumer appendix if A1b is deferred; **the over-refusal
   is acceptable as a documented v1 limitation only, and A1b is recommended
   before the shell exposes a same-named pair.** Add the four-cell matrix and
   the measured `SHOW CONSTRAINTS` survivor assertions.
4. **A2-R4 — `FACT-HOME-WIKI` (MED, M3).** Require the home document's wiki to
   equal `wikiId`; update the ER-01W/§14.8 contract; test same-wiki accept and
   cross-wiki refusal.
5. **A2-R5 — `FACT-RESPONSE-ATOMICITY` (MED, M4).** Remove the post-commit
   fallible reads from the fact mutation response path; fold the staleness
   propagation into the mutation transaction or make its failure a separate
   degraded cause; add the "commit succeeded, response read failed" seam/test.
6. **A2-R6 — `WIRE-DOC-CONFORMANCE` (LOW, L3–L7).** Correct
   `document_in_use` → `doc_in_use`, the ER-01W `document_not_found` note, the
   version-log type scope and the A1 owner-name entry, the A1 legacy
   single-entity residual, and the `concurrent_declarations` wording/test
   (idempotent 200 vs 409). This is the docs/contracts pass the tracker owes
   anyway.
7. **A2-R7 — `A2-EDGE-HARDENING` (LOW, L1/L2/L8/L9).** Treat `precondition:"0"` as
   absent (or refuse it), make the instance page total at `u64::MAX` (compute the
   offset like `list_documents`), and bench/batch the boot validator.
8. **A2-R8 — `A2-BLIND+PBT` (gate).** Land the blind set and property register
   over the invariants in §3.2, with a wire-level blind set (spawned server) and
   a public-store property layer; include the missing concurrency and
   post-commit-fault rows. Run it alongside R1 so the fixes are pinned by
   spec-derived assertions, then re-baseline the tracker counts.

**Verification status (not the AGENTS trio):** the three targeted suites are
green (56/0, 16/0, 19/0/2); the A1 commit's full-suite 1002/0/3 claim, `cargo
build`, `fmt --check` and `clippy --all-targets` were **not re-run** in this
read-only pass (UNVERIFIED). The external probe set is 13 cells: 8 distinct
findings (H1, H2, H3, M1, M2, M3, L1, L2) + 2 genuine held results + 1
disproved cell + 2 extra legs. Seven of the 8 findings are red cells (H2 and M2
each have two legs; the slash-key cell is the disproved contract note —
percent-encoding works live — and is not a finding); H1 is the one **passing**
cell among the findings, because its assertion deliberately pins the bug (it
asserts the 503 lockout). The other two passing cells are the genuine held
results (the rename refusal and the grammar-limit constraint).

## 6. Decisions (2026-12-17) — chosen, IN FORCE; the batched-commits revisit is a future update

The user took both proposed rules **as recommended** and **as the current version**:
the fixes land now, and the batched-commits revisit is a **future update** (it
will revisit the document/registry commit paths, not gate these rules):

| Finding | Decision | Status |
| --- | --- | --- |
| **H2** — annotations orphaned by a document delete/rewrite | **A. Cascade**: annotations follow their home document (delete/rewrite remove them), with immediate status revalidation | **IN FORCE — landed by R1/R2** (`fix/a2-integrity`: the delete removes every annotation whose identity lives in `D` in the same transaction; the rewrite prunes exactly the vanished identities and keeps the survivors; a dirty flag revalidates on the next validity read) |
| **H3** — a rewrite dangling a committed fact's citations/home | **A. Refuse**: `updateDocument` refuses (`DocumentInUse`/409) when a committed fact's citation **or home** is among the removed nodes; the fact update route is the remedy | **IN FORCE — landed by R1/R2** (`update_document` gates on every committed `:Fact`, cross-wiki citations included, before any deletion in its own transaction; the fact update re-points a citation first, and a home-vanishing fact is retired with the delete route) |
| **H1** — a required-property declaration locking the write path | validate-first (400 when existing instances cannot satisfy it) + immediate status revalidation (no choice was offered; it is the R1 rule) | **IN FORCE — landed by R1/R2** (default-less `required:true` over existing instances is refused 400 with the identities and no version bump; a supplied default is materialized on those rows in the declaration transaction; property declarations and migrations revalidate inline, while type/constraint/tombstone declarations and data writes set the dirty flag) |

The rest of the order (R3 A1b entity-scoped labels; R4 fact home wiki; R5
response atomicity; R6 wire conformance; R7 edge hardening; R8 blind+PBT) remains
as recommended in §5, scheduled as future updates. The findings are not
withdrawn; the report stays the record.

**B2 LANDING (2026-12-18, `feat/fact-write-hardening`).** Four findings are now
**CLOSED**: **M3** (`A2-R4` home wiki), **M4** (`A2-R5` response atomicity),
**L1** and **L9** (the two `A2-R7` halves). Each finding above carries its dated
closure block; R7's remaining halves (**L2** the `u64::MAX` page and **L8** the
annotator bench) and **R3/R6/R8** stay as recommended. No new route, error code
or census row moved.

**B3–B4 LANDING (2026-12-18, `feat/a2-low-sweep`).** The remaining LOW findings
are **CLOSED**: **L2** (the total `u64::MAX` instance page, with the sibling
paged reads pinned), **L3** (`doc_in_use` in §14.9, dated), **L4** (the ER-01W
`not_found` correction, dated), **L7** (the instance-write lock, four concurrency
cells, §3.4 corrected to the idempotent outcome) and **L8** (the boot validator
batched after an 18.5-minute 10k measurement; 1k/10k deltas now 0.17 s / 2.17 s,
against a stated 250 ms / 5 s budget). **R3/A1b + L5 + L6 are landed by B1**
(`c01bf55`, `feat/ontology-entity-labels`, unmerged here) and **R6's remaining
docs half is the B3 corrections**; **R8** (the blind set + property register over
§3.2) stays future. No new route, error code, wire byte or census row moved.
