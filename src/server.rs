//! §7.2 P2 — the pure server-side mapping fns (the §11 status rendering, the
//! NEW-2 request-decode outcome, and the 14-row routing table).
//!
//! These are pure synchronous fns over values — no tokio runtime, no engine
//! instance — so the TestWriter's conformance + property suites reach them as
//! `gnosis::server_status`, `gnosis::request_decode_status` and
//! `gnosis::route_bijection`. The `gnosis-server` bin consumes the same fns for
//! its live transport rendering.
//! Contract: `docs/specs/p2-gnosis-server.md` §7.1 / §7.2 / §5.2.

use crate::store::StoreError;
use crate::wire::decode::DecodeError;

/// The server-side §11 mapping of a `StoreError` to its HTTP status + wire code
/// (§7.1). Total over the §11 map (**24** rows after D-41's dimension-mismatch
/// row and ER-01 E1's `fact_not_found` row; D-D1's §2.14 fold added the 22nd);
/// the wire code is always `e.wire_code()` (the server never invents a code).
/// `None` for a variant with no §11 row (there is none among the 24).
pub fn server_status(e: &StoreError) -> Option<(u16, &'static str)> {
    use StoreError::*;
    let status = match e {
        DocumentNotFound => 404,
        // ER-01 E1 — the served fact read's unknown key is a not-found (404),
        // distinct from `DocumentNotFound`'s 404 `not_found` code.
        FactNotFound => 404,
        WikiNotFound => 404,
        ValidationError(_) => 400,
        ConflictError => 409,
        DocumentInUse => 409,
        InvalidState => 409,
        UnresolvedReference => 422,
        EngineUnavailable => 503,
        EngineError => 502,
        TraceUnavailable => 502,
        HopLimitExceeded => 422,
        CycleDetected => 409,
        EmbeddingUnavailable => 503,
        // D-41: a persisted-store/provider width mismatch is an availability
        // condition of the vector leg (503), not `engine_error`/502 — the
        // provider answered a well-formed vector, the store simply cannot use it.
        EmbeddingDimensionMismatch { .. } => 503,
        VectorIndexUnavailable => 503,
        LexicalIndexUnavailable => 503,
        RerankerUnavailable => 503,
        CompressionFailed => 500,
        HyDEGenerationFailed => 500,
        MultiQueryExpansionFailed => 500,
        CommunityNotFound => 404,
        SubTaskDagFailed => 500,
        // §2.14 clause 2 (D-D1): the map's **22nd** row — a durable write failed,
        // so this is an **availability** condition of the durable write path (503),
        // not 502's "an upstream produced a malformed result" over-approximation.
        PersistenceUnavailable => 503,
    };
    Some((status, e.wire_code()))
}

/// The NEW-2 transport-level request-decode outcome (§7.2): a malformed CRUD
/// request / unknown method is a client 4xx (400/422), **never** a
/// `StoreError`-mapped 502. Total over the 5 request-decode `DecodeError`
/// variants; the other `DecodeError` variants are response/SSE-side, not
/// request-decode outcomes, so they map to `None`.
pub fn request_decode_status(e: &DecodeError) -> Option<u16> {
    use DecodeError::*;
    let status = match e {
        InvalidJson(_) => 400,
        InvalidEnvelope(_) => 400,
        UnknownMethod(_) => 422,
        UnsupportedSchemaVersion(_) => 400,
        UnknownIdFormat(_) => 400,
        _ => return None,
    };
    Some(status)
}

/// The (path, handler) routing table — a bijection (§5.2): the 11 CRUD
/// paths equal the P1a `ENGINE_ENDPOINTS` paths verbatim, plus the 3 retrieval
/// trio paths, plus U4's 3 rows (`GET /changes`, `GET /wikis/:id/nodes`,
/// `GET /wikis/:id/edges` — `docs/specs/u4-cursor-paged-reads.md` §2.2/§2.3/§7:
/// `14 + 3 = 17`), plus `A2`'s 4 override rows (`docs/specs/a2-override-routes-spec.md`
/// §2.2/§2.3: the four manual-override surfaces, `17 + 4 = 21`). Each path maps
/// to exactly one handler and each handler is reachable by exactly one path.
/// **No pre-growth row is reordered** (§4.3's verbatim-equality guard): `A2`'s
/// four rows are **APPENDED** after row 17, never interleaved (§2.2 note 3).
///
/// **Dated marker (`A2` GREEN STAGE, 2026-09-22).** This doc comment and the
/// table below carried the **17**-row arithmetic (`14 + 3 = 17`, kept as the
/// dated record). **`U5-INDEX-AVAILABILITY` (2026-09-27) adds a 22nd row —
/// `POST /engine/maintenance` -> `engine_maintenance_handler`, the operator-only
/// repair route (`docs/specs/u5-index-availability.md` §4; `engine-wire-contract.md`
/// §14.6), so in force the table carries **23** rows (`17 + 4 + 1 + 1`; the
/// `21`-row spelling is this unit's dated record), and `ENGINE_ENDPOINTS` stays
/// **11** — the maintenance row is not a `CrudMethod` and not a CRUD path, so it
/// joins `A2`'s override family's side of the table as its own operator family
/// (`A2`'s four rows keep their own `OverrideMethod` discriminator and their own
/// `OVERRIDE_ENDPOINTS` constant, `src/wire/graph.rs`).
///
/// **O1 (`ONTOLOGY-SURFACE`, 2026-12-11)** appends the **23rd** row —
/// `GET /ontology` -> `ontology_read_handler`, the registry read surface
/// (`docs/specs/ontology-surface-spec.md` §3.1). Rows 1–22 keep their positions
/// and bytes; the `22`-row census in the moved suites is this unit's dated
/// record.
///
/// **O2 (`ONTOLOGY-SURFACE`, 2026-12-11)** appends the **24th** row —
/// `POST /ontology/types` -> `declare_ontology_type_handler`, the custom-type
/// declaration surface (spec §3.1 row 24). Rows 1–23 keep their positions and
/// bytes; the `23`-row census in the moved suites is this unit's dated record.
///
/// **O3 (`ONTOLOGY-SURFACE`, 2026-12-11)** appends rows **25/27/28** in path
/// order — `POST /ontology/properties` (property declaration),
/// `GET /ontology/instances` (paged instance read) and
/// `POST /ontology/instances` (instance write). Rows 1–24 keep their positions
/// and bytes.
///
/// **O4 (`ONTOLOGY-SURFACE`, 2026-12-11)** inserts row **26** —
/// `POST /ontology/constraints` -> `declare_ontology_constraint_handler` — at
/// its numeric path position, between the property row (25) and the instance
/// rows (27/28), so rows 1–25 keep their positions and the O3 rows keep their
/// identities. The table carries **28** rows and the live `router()` **25**
/// registrations (the instances path carries two verbs). No drop route exists
/// (§5.4).
///
/// **C3 (`COMMIT-BATCHED-WRITES`, 2026-12-19)** appends the **34th** row —
/// `POST /batch` -> `batch_handler`, the ordered atomic batch surface
/// (`docs/specs/commit-batched-writes-review.md` §4/§12 decision 1). Rows 1–33
/// keep their positions and bytes; the live `router()` carries **31**
/// registrations. `ENGINE_ENDPOINTS` stays **11** and the §11 code table stays
/// **24**: the batch borrows its ops' codes and adds none of its own.
///
/// **`ONTOLOGY-SHOULD-HAVE` unit 1 (2026-12-19)** appends the six **record**
/// rows — `POST|GET /wikis/:id/rules`, `POST /wikis/:id/rules/:rule_key/retire`,
/// `POST|GET /wikis/:id/waivers`, `POST /wikis/:id/waivers/retire` — so the
/// table carries **40** rows over **34** distinct paths and the live `router()`
/// carries **35** registrations (one `.route(` per new path). Rows 1–34 keep
/// their positions and bytes; `ENGINE_ENDPOINTS` stays **11**, the §11 code
/// table **24**, `BATCH_METHODS` **8** and the `/changes` kind set **21**
/// (`docs/specs/ontology-should-have-review.md` §5.1; E1-7 splits the seventh
/// route, `GET /wikis/:id/incomplete`, into unit 2, and E1-11 records that the
/// landed numbering is rows **35–40** — the spec table's plan numbers them
/// 35–37 / 39–41).
///
/// **`ONTOLOGY-SHOULD-HAVE` unit 2 (2026-12-19)** appends the **seventh** route
/// — `GET /wikis/:id/incomplete` -> `list_incomplete_handler` (§5.5) — so the
/// table carries **41** rows over **35** distinct paths and the live `router()`
/// carries **36** registrations. Rows 1–40 keep their positions and bytes.
/// The unit is **read-side only**: `ENGINE_ENDPOINTS` stays **11**, the §11 code
/// table **24**, `StoreError` **24**, `BATCH_METHODS` **8**, the `/changes` kind
/// set **21**, `INIT_CONSTRAINTS` **7** and `registrySchemaVersion` **3**.
///
/// **`WIKI-COMPILATION-SETTINGS` (2026-12-22)** appends the three **record**
/// routes — `POST|GET /wikis/:id/settings` and
/// `POST /wikis/:id/settings/:setting_key/retire` — so the table carries **44**
/// rows over **37** distinct paths and the live `router()` carries **38**
/// registrations. Rows 1–41 keep their positions and bytes.
///
/// **`WIKI-EXPORT` (2026-12-22)** appends the **45th** row —
/// `GET /wikis/:id/export` -> `export_wiki_handler`, the per-wiki graph export
/// (`docs/specs/wiki-export-review.md` §3 WX-1; `engine-wire-contract.md`
/// §14.14) — so the table carries **45** rows over **38** distinct paths and the
/// live `router()` carries **39** registrations. It is **GET-only**, so it adds
/// **one path and no two-verb path**: the identity stays
/// `45 rows = 38 paths + 7` (`TWO_VERB_PATHS` is unmoved at `[&str; 7]`), and
/// `AUTH 44 = rows 45 − 1` (only `GET /engine/status` is exempt). The unit is
/// read-side only: `ENGINE_ENDPOINTS` stays **11**, the §11 code table **24**,
/// `StoreError` **24**, the `/changes` kind set **21**, `BATCH_METHODS` **8**,
/// `INIT_CONSTRAINTS` **7** and `registrySchemaVersion` **3**.
///
/// **`WIKI-IMPORT` (2026-12-23)** appends the **46th** row —
/// `POST /wikis/:id/import` -> `import_wiki_handler`, the per-wiki graph import
/// (restore) (`docs/specs/wiki-import-review.md` §3 WI-1; `engine-wire-contract.md`
/// §14.15) — so the table carries **46** rows over **39** distinct paths and the
/// live `router()` carries **40** registrations. It is **POST-only**, so it adds
/// **one path and no two-verb path**: the identity is `46 rows = 39 paths + 7`
/// (`TWO_VERB_PATHS` is unmoved at `[&str; 7]`), and `AUTH 45 = rows 46 − 1`.
/// The unit adds no §11 code, no `StoreError` variant, no `/changes` kind, no
/// `ENGINE_ENDPOINTS` row and no batch method; its route-scoped body bound
/// (`413 payload_too_large`, D-WI-9 = A) is a transport code, not a §11 row.
///
/// **`ONTOLOGY-WIKI-SCOPED` (2026-12-24)** appends the **47th** row —
/// `GET /wikis/:id/ontology` -> `wiki_ontology_read_handler`, the per-wiki
/// ontology registry read (`docs/specs/ontology-wiki-scoped-review.md` OW-7) —
/// so the table carries **47** rows over **40** distinct paths and the live
/// `router()` carries **41** registrations. It is **GET-only**, so it adds
/// **one path and no two-verb path**: the identity is `47 rows = 40 paths + 7`
/// (`TWO_VERB_PATHS` is unmoved at `[&str; 7]`), and `AUTH 46 = rows 47 − 1`.
/// `ENGINE_ENDPOINTS` stays **11**, the §11 code table **24**, `StoreError`
/// **24**, the `/changes` kind set **21**, `BATCH_METHODS` **8** and
/// `INIT_CONSTRAINTS` **7**; the record format moves **3 ⇒ 4** (OW-16).
pub fn route_bijection() -> &'static [(&'static str, &'static str)] {
    &[
        // 11 CRUD paths (verbatim from P1a `ENGINE_ENDPOINTS`).
        ("POST /documents", "create_document"),
        ("GET /documents/:id", "get_document"),
        ("POST /documents/:id/update", "update_document"),
        ("DELETE /documents/:id", "delete_document"),
        ("POST /documents/:id/publish", "publish_document"),
        ("POST /documents/:id/unpublish", "unpublish_document"),
        ("POST /documents/:id/archive", "archive_document"),
        ("GET /documents", "list_documents"),
        ("POST /wikis", "create_wiki"),
        ("GET /wikis/:id", "get_wiki"),
        ("GET /wikis", "list_wikis"),
        // 3 retrieval-trio paths.
        ("POST /rag/query", "rag_query"),
        ("GET /rag/stream", "rag_stream"),
        ("GET /engine/status", "engine_status"),
        // U4's 3 rows (the paged wiki-scoped reads + the change feed).
        ("GET /changes", "changes_feed"),
        ("GET /wikis/:id/nodes", "list_wiki_nodes"),
        ("GET /wikis/:id/edges", "list_wiki_edges"),
        // A2's 4 override rows (§2.2's table, APPENDED after row 17). Each is
        // POST-only and carries its own handler (§2.2 note 2: the handler
        // bijection holds only with four distinct names).
        ("POST /graph/communities", "declare_community_handler"),
        (
            "POST /graph/communities/:id/summary",
            "update_community_summary_handler",
        ),
        ("POST /graph/entities/resolve", "resolve_entities_handler"),
        ("POST /graph/facts/merge", "merge_facts_handler"),
        // **`U5-INDEX-AVAILABILITY` M4** (§4.2 item 3 / §8.2) — the operator-only
        // repair route, APPENDED as the **22nd** row so no pre-growth row moves:
        // `POST /engine/maintenance` ⇒ `engine_maintenance_handler`. It is
        // POST-only, carries its own distinct handler name, and is registered with
        // a **19th** `.route(` inside the bin's `fn router` (§8.3 N1/N4/N7/N10 move
        // with it). The route reads STORE STATE (`embedding_provider()`), never
        // configuration, and it is OPERATOR-ONLY — part of no consumer interface.
        ("POST /engine/maintenance", "engine_maintenance_handler"),
        // **O1 (`docs/specs/ontology-surface-spec.md` §3.1)** — the ontology read
        // surface, APPENDED as the **23rd** row so rows 1–22 keep their positions
        // and bytes. It is GET-only, carries its own distinct handler name
        // (`ontology_read_handler`) and is registered with a **20th** `.route(`
        // inside the bin's `fn router`. The body is the registry only (plain
        // `application/json`, no envelope, no graph scan).
        ("GET /ontology", "ontology_read_handler"),
        // **O2 (`docs/specs/ontology-surface-spec.md` §3.1 row 24)** — the custom
        // type declaration surface, APPENDED as the **24th** row so rows 1–23
        // keep their positions and bytes. POST-only, its own distinct handler
        // (`declare_ontology_type_handler`) and registered with a **21st**
        // `.route(` inside the bin's `fn router`. The body is the F2 envelope with
        // `payload.method = "declareOntologyType"`; an applied declaration is a
        // committed mutation with a commit bookmark, an identical redeclaration is
        // the read-only no-op shape, and **no `/changes` frame is emitted** (§3.4).
        ("POST /ontology/types", "declare_ontology_type_handler"),
        // **O3 (`docs/specs/ontology-surface-spec.md` §3.1 rows 25/27/28)** —
        // the property-declaration and instance rows, APPENDED in path order so
        // rows 1–24 keep their positions and bytes. The two `/ontology/instances`
        // rows share one path but carry distinct handlers (GET read / POST
        // write); the handler bijection stays pairwise distinct.
        (
            "POST /ontology/properties",
            "declare_ontology_property_handler",
        ),
        // **O4 (`docs/specs/ontology-surface-spec.md` §3.1 row 26)** — the
        // constraint declaration surface, INSERTED at its numeric path position
        // (after the property row, before the instances rows) so the table's
        // rows 1–25 keep their positions and the O3 rows 27/28 keep their
        // identities. POST-only, its own distinct handler
        // (`declare_ontology_constraint_handler`), one more `.route(` in the
        // bin. It compiles a label-scoped relate constraint; **there is no drop
        // route** (§5.4).
        (
            "POST /ontology/constraints",
            "declare_ontology_constraint_handler",
        ),
        ("GET /ontology/instances", "list_ontology_instances_handler"),
        (
            "POST /ontology/instances",
            "assign_ontology_instance_handler",
        ),
        // **ER-01 E1 (2026-12-16)** — the two **fact read** rows, APPENDED after
        // the ontology rows (29 and 30) so rows 1–28 keep their positions and
        // bytes. GET-only, one distinct handler each, plain JSON; the page is
        // `{items,total,page,page_size,cursor,watermark}` and the item carries
        // the read-only `authorship`. No writer is added, no `Cites` edge, no
        // change row, and `ENGINE_ENDPOINTS` stays **11**.
        ("GET /wikis/:id/facts", "list_facts_handler"),
        ("GET /wikis/:id/facts/:fact_key", "get_fact_handler"),
        // **ER-01W W1 (2026-12-16)** — the fact **create** row, APPENDED as the
        // **31st** row so rows 1–30 keep their positions and bytes. POST-only,
        // its own distinct handler (`create_fact_handler`); `payload.method =
        // "createFact"`. The fact and its `:Change` row (`kind: create_fact`)
        // commit in one transaction, and that row's `seq` is the response's
        // decimal `commitToken`. `ENGINE_ENDPOINTS` stays **11** and the §11
        // code table stays **24**.
        ("POST /graph/facts", "create_fact_handler"),
        // **ER-02 W3/W4 (2026-12-17)** — the fact **lifecycle** rows, APPENDED
        // as rows **32** and **33** so rows 1–31 keep their positions and bytes
        // (`docs/specs/er-02-fact-lifecycle-review.md` §4, decisions 1/5). Both
        // are POST-only action routes with their own distinct handlers; the key
        // is the `:fact_key` path segment and is never a body field. The update
        // writes its `update_fact` row (an existing kind) and the delete its
        // **`delete_fact`** row (the closed set's 21st kind); each row's `seq` is
        // that response's decimal `commitToken`, and a precondition mismatch is
        // the landed 409 `conflict` with nothing written. `ENGINE_ENDPOINTS`
        // stays **11**, the §11 code table stays **24**, and the create route's
        // args gain only the optional `nodeId`.
        ("POST /graph/facts/:fact_key/update", "update_fact_handler"),
        ("POST /graph/facts/:fact_key/delete", "delete_fact_handler"),
        // **C3 (`docs/specs/commit-batched-writes-review.md` §4/§12,
        // `docs/specs/engine-wire-contract.md` §14.10)** — the commit-batched
        // write surface, APPENDED as the **34th** row so rows 1–33 keep their
        // positions and bytes. POST-only, its own distinct handler
        // (`batch_handler`), registered with one more `.route(` in the bin. The
        // payload carries `{operations, atomic, dryRun?}`; results are the
        // ops' own single-write bodies with per-op tokens and a cursor.
        ("POST /batch", "batch_handler"),
        // **`ONTOLOGY-SHOULD-HAVE` unit 1 (2026-12-19)** — the six **record**
        // routes of `docs/specs/ontology-should-have-review.md` §5.1 (the spec
        // table's rows 35–37 and 39–41; **in this table they land as 35–40**
        // because the seventh, `GET /wikis/:id/incomplete`, is unit 2 — erratum
        // E1-11), so rows 1–34 keep their positions and bytes and the table
        // carries **40** rows over **34** distinct paths. The two-verb `/rules`
        // and `/waivers` paths are each registered with ONE `.route(` chaining
        // `.post().get()`, so the live router carries **35** registrations.
        // `ENGINE_ENDPOINTS` stays **11**, the §11 code table stays **24**,
        // `BATCH_METHODS` stays **8** and no `/changes` kind is added.
        ("POST /wikis/:id/rules", "declare_rule_handler"),
        ("GET /wikis/:id/rules", "list_rules_handler"),
        (
            "POST /wikis/:id/rules/:rule_key/retire",
            "retire_rule_handler",
        ),
        ("POST /wikis/:id/waivers", "declare_waiver_handler"),
        ("GET /wikis/:id/waivers", "list_waivers_handler"),
        ("POST /wikis/:id/waivers/retire", "retire_waiver_handler"),
        // **`ONTOLOGY-SHOULD-HAVE` unit 2 (2026-12-19)** — the seventh route,
        // the derived incomplete view (`docs/specs/ontology-should-have-review.md`
        // §5.5/SH-17…SH-46; erratum E1-11 puts it at row **41**, appended after
        // the six record rows so rows 1–40 keep their positions and bytes).
        // GET-only, its own distinct handler (`list_incomplete_handler`), one
        // more `.route(` in the bin. It is a **read**: it writes no rule, no
        // waiver, no cache and no `/changes` row (SH-26). `ENGINE_ENDPOINTS`
        // stays **11**, the §11 code table **24**, `StoreError` **24**,
        // `BATCH_METHODS` **8** and the `/changes` kind set **21**.
        ("GET /wikis/:id/incomplete", "list_incomplete_handler"),
        // **`WIKI-COMPILATION-SETTINGS` (2026-12-22)** — the opaque per-wiki
        // settings record (`docs/specs/wiki-compilation-settings-review.md` §5;
        // rows **42–44**, appended after row 41 so rows 1–41 keep their positions
        // and bytes). The two-verb `/settings` path is registered with ONE
        // `.route(` chaining `.post().get()`, so the live router carries **38**
        // registrations over **44** rows and **37** distinct paths. The settings
        // family adds no §11 code, no `StoreError` variant, no `/changes` kind
        // and no `ENGINE_ENDPOINTS` row.
        ("POST /wikis/:id/settings", "declare_wiki_setting_handler"),
        ("GET /wikis/:id/settings", "list_wiki_settings_handler"),
        (
            "POST /wikis/:id/settings/:setting_key/retire",
            "retire_wiki_setting_handler",
        ),
        // **`WIKI-EXPORT` (2026-12-22)** — the per-wiki graph export
        // (`docs/specs/wiki-export-review.md` §3 WX-1; **row 45**, APPENDED
        // after the settings unit's rows 42–44 so rows 1–44 keep their positions
        // and bytes). GET-only, its own distinct handler
        // (`export_wiki_handler`), one more `.route(` in the bin's `router()`.
        // It is **not** an eighth two-verb path (`TWO_VERB_PATHS` stays
        // `[&str; 7]`), adds **no** §11 code, **no** `StoreError` variant, **no**
        // `/changes` kind and **no** `ENGINE_ENDPOINTS` row: it is a plain-JSON,
        // paged **read** whose outcome set is `400 validation_error`,
        // `404 wiki_not_found`, `502 engine_error`, `503 persistence_unavailable`
        // plus the transport `401` and the `200 retry:true` "the store moved"
        // outcome (WX-9). In force the table carries **45** rows over **38**
        // distinct paths and the live `router()` carries **39** registrations.
        ("GET /wikis/:id/export", "export_wiki_handler"),
        // **`WIKI-IMPORT` (2026-12-23)** — the per-wiki graph import (restore)
        // (`docs/specs/wiki-import-review.md` §3 WI-1; **row 46**, APPENDED after
        // the export's row 45 so rows 1–45 keep their positions and bytes).
        // POST-only, its own distinct handler (`import_wiki_handler`), one more
        // `.route(` in the bin's `router()`. It is **not** an eighth two-verb path
        // (`TWO_VERB_PATHS` stays `[&str; 7]`), adds **no** §11 code, **no**
        // `StoreError` variant, **no** `/changes` kind and **no**
        // `ENGINE_ENDPOINTS` row: it is a bespoke-payload **write** in the batch's
        // F2 frame whose outcome set is `400 validation_error`, `409 conflict`,
        // `502 engine_error`, `503 persistence_unavailable` at `payload.error`,
        // plus the bare `400 invalid_envelope`, the transport `401` and the route's
        // own `413 payload_too_large` (D-WI-9 = A). In force the table carries **46**
        // rows over **39** distinct paths and the live `router()` carries **40**
        // registrations.
        ("POST /wikis/:id/import", "import_wiki_handler"),
        // **`ONTOLOGY-WIKI-SCOPED` OW-7 (row 47)** — the per-wiki ontology
        // registry read, APPENDED after the import row so every pre-growth row
        // keeps its position and bytes. GET-only, one distinct path, one handler.
        ("GET /wikis/:id/ontology", "wiki_ontology_read_handler"),
    ]
}
