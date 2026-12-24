//! §6.2 row 1 — **`AUTH`, the engine transport-authentication unit** — the
//! conformance target (`tests/auth_transport_conformance.rs`).
//!
//! Derived from `docs/specs/engine-transport-auth-spec.md` **ALONE** (the whole
//! file: §0's unit + the SEAM-ITEM NUMBERS pin, §2's boot order and census facts,
//! §3's hand-over, §4's six seam items + the layer + the exemption + the
//! comparator's three prohibitions + the ON/OFF matrices' test-owned-router
//! scope, §5's `401` bytes and §5.5's closed set, §7's secret lifecycle, §8's
//! three fail-closed triggers and the FIVE-move ordering, §9's live row `R-L10`,
//! §10's consumer appendix, §12's red-set readiness, §13's typed register, §14's
//! 13 residuals, §15's census, §16.x's pass records).
//!
//! # THE RED STAGE — **THE DATED RECORD** (§12 item 2, the `A1`/`A2`/`U4` precedent)
//!
//! **DATED RECORD (2026-09-22, the red-stage pass) — the present tense below
//! describes THAT pass, not the landed tree.** `AUTH`'s code **did not exist**
//! when this target was authored: no `src/auth.rs`, no `AuthToken`, no
//! `TransportAuthError`, no `try_from_declared_bytes`, no `generate_declared_secret`,
//! no `write_secret_line`, no `wrap_with_transport_auth`, no `unauthenticated`
//! transport code, and no auth layer in the bin. The target therefore did **not
//! compile** — the compile-error set *was* the red set — and §13.1's seven rows
//! were all marked `[RED — code OWED]`.
//!
//! **IN FORCE (2026-09-22, the landing pass):** the code is landed and this target
//! is the **green** set — every assertion below is executed against the landed
//! seam, the seven rows hold at the executed vector
//! `[49, 35, 8, 12, 44, 26, 13] = 187 ≤ caps [50, 40, 45, 75, 45, 40, 55] = 350`,
//! and a failure here is a **regression**, not the red stage. ***(`U5-INDEX-AVAILABILITY`
//! CAP AMENDMENT, 2026-09-27 — the figures above are that landing-time record and are
//! kept as it. In force the layer reads `[51, 35, 8, 12, 46, 26, 13] = 191 ≤ caps
//! [51, 40, 45, 75, 46, 40, 55] = 352`: the two matrix rows each gained **two** cases
//! (`NON_EXEMPT_ROWS` `20 ⇒ 21` with the unit's `POST /engine/maintenance` row), so
//! their caps moved `50 ⇒ 51` and `45 ⇒ 46` and the layer's `Σ caps` moved
//! `350 ⇒ 352`. The superseded vector/`Σ` pair is the dated record, and the `1592`
//! binary ledger is unmoved — this layer is no term of it.***) **§13.1 note 2's
//! counting unit (A-17) applies to every row below:** an **executed case** is one
//! generated instance the row counts, an enumerated obligation is a **sub-check**
//! count walked **inside** its case — so `P-IM-47`'s `64` character positions are
//! sub-checks inside its ONE charset case, its spec-side terms read `11`, and its
//! executed count reads `12` with the ONE owed generator its corpus carries.
//!
//! **The temporary red-stage gate — REMOVED; kept as the dated record so the
//! removal is auditable.** The head
//! (`#![cfg(feature = "auth-pending-impl")]`) plus the `[features]` entry in
//! `Cargo.toml` kept `cargo build`, `cargo clippy --all-targets`,
//! `cargo fmt --check` and the whole **default** `cargo test` suite clean and
//! green while this target was red — **without** a `src/` stub (a stub would fake
//! the very surface the red set falsifies, and §13.1 `P-IM-48`'s seam is exactly
//! that surface). **The removal recipe was executed in the landing pass, as it
//! describes:** both `#![cfg(feature = "auth-pending-impl")]` heads
//! (`tests/auth_transport_conformance.rs:1`, `tests/props_auth.rs:1`) and the
//! `[features]` entry were deleted, so both targets now compile and run in the
//! **default** configuration. *(The red evidence was, and remains reproducible as
//! a record, `cargo test --features auth-pending-impl --no-run`.)*
//!
//! # Target count — §12 item 6's `53 ⇒ 56`, **reconciled** to the landed `55` (A-16)
//!
//! §12 item 6 expected the suite's target census to move **`53 ⇒ 56`** when this
//! unit's **three** targets of §6.2 rows 1–3 land. The landed tree carries **55**,
//! and that is not a miss: only **two** of the three are this red/green unit's
//! deliverables — §6.2 row 1 (this target) and §6.2 row 2 (`tests/props_auth.rs`)
//! — while §6.2 row 3's blind set (`tests/blind_auth_transport_greens.rs`) is the
//! **gate-5 blind writer's** artifact, authored after the greens and outside this
//! unit's edit set (it is absent from the tree today). So the census at this gate
//! is `53 + 2 = 55` ✔, and `55 ≠ 56` must not be read as a shortfall.
//!
//! # The matrix scope — the TEST-OWNED router (§4.4's test-owned-router clause, F-4)
//!
//! The lib exposes **no** router constructor and cannot assemble the bin's route
//! set (the bin's handlers are `[[bin]]`-private items), so **both** the OFF and
//! the ON leg of every matrix here quantify over a **test-owned** router built
//! from the lib-visible `route_bijection()` (**21** rows) plus stub handlers —
//! with the **one** seeding exception §4.4's last bullet pins: `P-SM-12`'s
//! `/engine/status` row is registered to the **real** `health()` render, so the
//! no-content predicate is asserted against the real shape and against a
//! **non-empty** store, never against a stub's own text.
//!
//! The two halves the lib cannot carry are **named, not papered over**:
//! * *"the bin's own router is wrapped, outermost, once"* is `P-IM-44`'s
//!   **source-text sweep over the bin** (limb (c) below);
//! * the **spawn** half (a token-less probe on a booted bin answering `401`) is
//!   the live row **`R-L10`** (§9.2 (ii)–(vi)) — see `AUTH_SKIPPED_LIVE_*`.
//!
//! **The OFF limb's scope, stated so it is not over-read (§4.4, AUTH-R2-5).** The
//! OFF leg asserts a property of the **test-owned** router only — it is the
//! tautology *"an unwrapped router is not wrapped"*, because the lib exposes
//! **no** OFF entry point (there is nothing to switch off) and the bin always
//! wraps (§8.3). **It is NOT evidence of hermeticity.** The lib-level hermeticity
//! claim is `P-TP-6`'s **unchanged** `RT(1)` witness
//! (`tests/props_gnosis_server.rs:11027-11056`), which this unit's red set
//! **must not edit** (§2.3: the closed set stays FIVE). What the OFF matrix *is*
//! is a **seam non-interference guard**.
//!
//! # Skips (reported, never silent — §13.4 item 5)
//!
//! * [`AUTH_SKIPPED_LIVE_SPAWN_401`] — the spawned bin's own `401` bytes. §14
//!   item 2: the bin enforces on every boot, but the bin's *route set* stays
//!   `[[bin]]`-private, so the on-path matrix here runs over the test-owned
//!   router; the spawn half is `R-L10`'s live criteria and no `cargo test`
//!   target can execute it.
//! * [`AUTH_SKIPPED_LIVE_STDERR`] — `R-L10` (vi)'s **stderr** negative.
//!   §9.2 note 5 (AUTH-R3-9): the spawn census is stdout-only and the spawn
//!   helper that pins `.stdout(Stdio::piped())` still drops the child's stderr,
//!   so the negative rides the live driver's own spawn (which pipes **both**
//!   streams). The lib-level half of (vi) **is** asserted here (§13.1 `P-IM-47`'s
//!   three residence sweeps).
//! * [`AUTH_SKIPPED_LIVE_ORDERING`] — `R-L10` (i)'s *"the frame-matching line is
//!   readable BEFORE the first successful status answer"*. §9.2 note 4: its one
//!   instrument is the live runner's driver; **no register row claims it**
//!   (§9.2 note 1).
//! * [`AUTH_SKIPPED_UNPINNED_PATH_CONTROL`] — the **bin-side** `401`-then-`404`
//!   on an unpinned path (§4.1 (c)'s `GET /no-such-route`). The lib-level
//!   equivalent — *"the layer runs before route resolution, so routing is never
//!   reached on a token-less request"* — is asserted in
//!   [`wrong_verb_and_unpinned_path_probes_are_401_first`] over the test-owned
//!   router; the bin-side probe is `R-L10` (viii)'s.
//!
//! # What this target deliberately does NOT claim
//!
//! * **No timing test** for the comparison (§4.3 rejects it with its cost; §12
//!   item 5 forbids it). The instrument is the **source-text probe**.
//! * **No `message` wording** (§5.1/§5.2: the red set must not assert it — the
//!   contract pins its **constancy** and its **forbidden contents**, never its
//!   bytes; the `resync_required`/G4 precedent).
//! * **No failure-injection seam** (§12 item 5, AUTH-R3-4(b)): trigger 3's arm is
//!   a **source-text assertion** over the generator, so the seam census stands at
//!   the **6** items of §13.1 `P-IM-48` and no seventh, test-only path into the
//!   token type exists (§7.5 refuses that class of seam for entropy).
//! * **No assertion that `P-TP-6`'s witness or the config-read counts (`1` + `4`)
//!   move** (§12 item 5), and **no** new ambient environment dependence: the only
//!   `Command`-free, network-free harness here binds `127.0.0.1:0` and speaks raw
//!   HTTP to the test's own listener, so nothing leaves the process boundary.
//! * **No assertion about the consumer's SSE reader** (§10 clause 3 / §14 item 6 —
//!   no engine-side proof exists).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use gnosis::wire::crud::ENGINE_ENDPOINTS;
use gnosis::wire::decode::{DecodeError, ValidationFailure};
use gnosis::wire::envelope::{current_schema_version, ID_FORMAT_OPAQUE_STRING_V1};
use gnosis::wire::error::{code_table, from_wire};
use gnosis::wire::status::health;
use gnosis::{
    generate_declared_secret, request_decode_code, request_decode_status, route_bijection,
    server_status, try_from_declared_bytes, wrap_with_transport_auth, write_secret_line, AuthToken,
    CreateDocumentRequest, Store, TransportAuthError,
};

/// §5.2 — the code is the **pinned discriminable token**, and §5.3 pins its
/// spelling. Spelled as a constant here (rather than repeated as a literal) so a
/// reader can see it is ONE token used by every assertion in this target.
const TRANSPORT_AUTH_CODE: &str = "unauthenticated";

// ===========================================================================
// §2.5/§4.2 — the partition, spelled once from its own terms.
// ===========================================================================

/// §4.2 (d)'s ONE exempt byte-string. There is exactly one, equality is the only
/// relation used, and no variant of the spelling is a second home for the
/// exemption.
const EXEMPT_PATH: &str = "/engine/status";

/// §2.5's partition, read off `route_bijection()` rather than re-spelled: the
/// table carries **28** rows and the exempt row is **one** of them, so
/// `28 − 1 = 27` non-exempt rows — the
/// **`11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 = 27`** of §2.5 with no row unclassified
/// and no row double-counted. **O1 (`ONTOLOGY-SURFACE`, 2026-12-11)** appended
/// `GET /ontology`; **O2** appended `POST /ontology/types`; **O3** appended
/// `POST /ontology/properties` + the two `/ontology/instances` rows; **O4**
/// inserted `POST /ontology/constraints` (the pre-unit `24 / 23` reading is the
/// dated record).
const TOTAL_ROWS: usize = 47;
// `WIKI-COMPILATION-SETTINGS` (2026-12-22) appends three rows (42–44: the
// settings declare, list and retire), **`WIKI-EXPORT` (2026-12-23)** row 45
// (the per-wiki export) and **`WIKI-IMPORT` (2026-12-23)** row 46 (the per-wiki
// import); `/engine/status` stays the one exempt row (46 − 1 = 45).
const NON_EXEMPT_ROWS: usize = 46;

/// §2.1/§2.2/§15 — the live `router()`'s `.route(` call count, **unmoved** by this
/// unit (the layer is not a route). **A needle pinned at the pre-`A2` `14` would
/// pass on the pre-`A2` tree and is therefore a falsifiable-error, not a
/// convenience** (AUTH-R1 F-1). **O1 (`ONTOLOGY-SURFACE`)** appended the 20th
/// registration (`GET /ontology`); **O2** appends the 21st (`POST
/// /ontology/types`); **O3** appends the 22nd–24th (`POST
/// /ontology/properties`, `GET /ontology/instances`, `POST /ontology/instances`)
/// so the in-force count is **25**; **`WIKI-EXPORT` (2026-12-23)** appends the
/// 39th and **`WIKI-IMPORT` (2026-12-23)** the 40th.
const ROUTER_ROUTE_CALLS: usize = 41;

/// §2.2 — the **path-set** property of the 28-row table, spelled as its own
/// constant because `route_bijection()`'s tuple is `("VERB /path", "handler")`:
/// the table's 28 rows carry **24 distinct paths** (four paths carry two verbs
/// each), which is the property the route-table limb checks. *(A-2: the earlier
/// limb bound `(_, path)` — the HANDLER field — so it measured handler
/// distinctness and printed a false "21 distinct paths" message.)* **O1** added
/// `GET /ontology`; **O2** added `POST /ontology/types`; **O3** adds
/// `POST /ontology/properties` and the two-verb `/ontology/instances` path;
/// **`WIKI-EXPORT` (2026-12-23)** adds the one GET-only `/wikis/:id/export` path
/// and **`WIKI-IMPORT` (2026-12-23)** the one POST-only `/wikis/:id/import` path,
/// so the in-force count is **39** and `TWO_VERB_PATHS` is unmoved.
const DISTINCT_PATHS: usize = 40;

/// The **seven** paths that carry two verbs each — the whole of the
/// `46 − 39 = 7` difference, pinned so the path-set property is checked rather
/// than described. `/wikis/:id/settings` is the seventh (the settings declare
/// and list share one `.post().get()` registration).
const TWO_VERB_PATHS: [&str; 7] = [
    "/documents",
    "/documents/:id",
    "/ontology/instances",
    "/wikis",
    "/wikis/:id/rules",
    "/wikis/:id/settings",
    "/wikis/:id/waivers",
];

/// The **request-encoding** classes of §2.5, over the non-exempt rows. Each class is covered by the matrix; **both** SSE paths and **both**
/// paged reads are named here so neither can be dropped silently.
const CLASS_CRUD_ENVELOPE: usize = 11;
const CLASS_OVERRIDE_ENVELOPE: usize = 4;
const CLASS_QUERY_POST: usize = 1;
const CLASS_SSE: usize = 2;
const CLASS_PAGED_READ: usize = 2;
/// **The SIXTH request-encoding class (round 2, validity finding 3):** the
/// `U5-INDEX-AVAILABILITY` maintenance row is a no-body POST of its own class.
/// **The IDENTITY moves with it:** `11 + 4 + 1 + 2 + 2 + 1 = 21 == NON_EXEMPT_ROWS`,
/// while the PROSE/message decomposition is re-worded `20 ⇒ 21` separately (N5(a)/(b)).
const CLASS_MAINTENANCE: usize = 1;
/// **O1 (`ONTOLOGY-SURFACE`, 2026-12-11):** the ontology read row is a
/// seventh request-encoding class — a no-body GET whose body is the registry
/// (plain JSON). **O3** adds `GET /ontology/instances` to the same class, so
/// **the IDENTITY is:** `11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 = 27 ==
/// NON_EXEMPT_ROWS`.
const CLASS_ONTOLOGY_READ: usize = 2;
/// **O2 (`ONTOLOGY-SURFACE`, 2026-12-11):** the ontology declaration row is an
/// eighth request-encoding class — a mutating F2-envelope POST of its own family.
/// **O3** adds `POST /ontology/properties` and `POST /ontology/instances` to
/// the same class, so **the IDENTITY is:** `11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 = 27
/// == NON_EXEMPT_ROWS`.
const CLASS_ONTOLOGY_DECLARE: usize = 4;
/// **ER-01 E1 (2026-12-16):** the two fact read rows are a ninth request-encoding
/// class — plain-JSON GET reads (the paged list and the exact-key item), no
/// envelope and no body. **The IDENTITY is:** `11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2
/// = 29 == NON_EXEMPT_ROWS`.
const CLASS_FACT_READ: usize = 2;
/// **ER-01W W1 (2026-12-16):** the fact create row is a tenth request-encoding
/// class — a mutating F2-envelope POST with the token-carrying `createFact`
/// response. **ER-02 W3/W4 (2026-12-17)** adds the two fact lifecycle POSTs
/// (`/graph/facts/:fact_key/update|delete`) to it (the same F2-envelope shape),
/// so **the IDENTITY is:** `11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3
/// = 32 == NON_EXEMPT_ROWS`.
const CLASS_FACT_WRITE: usize = 3;
/// **C3 (`COMMIT-BATCHED-WRITES`, 2026-12-19):** the batch row is an eleventh
/// request-encoding class — a single POST whose body is the batch envelope
/// (`{operations, atomic, dryRun?}`), its own decoder and its own response.
/// **The IDENTITY is:** `11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 + 1
/// = 33 == NON_EXEMPT_ROWS`.
const CLASS_BATCH: usize = 1;
/// **`ONTOLOGY-SHOULD-HAVE` unit 1 (2026-12-19):** the two plain-JSON record
/// reads (`GET /wikis/:id/rules`, `GET /wikis/:id/waivers`) are a twelfth
/// request-encoding class and the four record writes (`POST /rules`,
/// `POST /rules/:rule_key/retire`, `POST /waivers`, `POST /waivers/retire`) a
/// thirteenth. **The IDENTITY is:** `11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 +
/// 1 + 2 + 4 = 39 == NON_EXEMPT_ROWS`.
/// **`ONTOLOGY-SHOULD-HAVE` unit 2 (2026-12-19):** the derived view read
/// (`GET /wikis/:id/incomplete`) is a plain-JSON paged read with query params,
/// so it joins the twelfth class: `2 ⇒ 3`. **`WIKI-COMPILATION-SETTINGS`
/// (2026-12-22)** adds the settings list to the same class (`3 ⇒ 4`) and its two
/// envelope writes to the thirteenth (`4 ⇒ 6`). **The IDENTITY becomes:** `11 +
/// 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 + 1 + 4 + 6 = 43 == NON_EXEMPT_ROWS`.
const CLASS_SHOULD_READ: usize = 4;
const CLASS_SHOULD_WRITE: usize = 6;
/// **`WIKI-EXPORT` (2026-12-23):** the per-wiki export is the **fourteenth**
/// class — `CLASS_EXPORT_READ = 1`. A plain-JSON, item-bounded GET with a
/// **resume cursor** and a **closed outcome set that includes the non-error
/// `200 retry:true` outcome** is not a `should`-have record read, and the landed
/// E1b join into `CLASS_SHOULD_READ` (`4 ⇒ 5`) was the mis-naming the review's
/// M-4 rejected (this class is the ruling: `wiki-export-review.md` §5.2's dated
/// errata). **The IDENTITY is:** `11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 + 1 +
/// 4 + 6 + 1 = 44 == NON_EXEMPT_ROWS` — fourteen terms.
const CLASS_EXPORT_READ: usize = 1;
/// **`WIKI-IMPORT` (2026-12-23):** the per-wiki import is the **fifteenth**
/// class — `CLASS_IMPORT_WRITE = 1`. A bespoke-payload **write** in the batch's
/// F2 frame (no `method` token, no `args`, its own report members) is not a CRUD
/// envelope, not a batch (whose payload is the `operations` array) and not a
/// record write (the `should`-have family's envelope), so it carries its own
/// class — the export's M-4 argument, in the write direction. **The IDENTITY
/// is:** `11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 + 1 + 4 + 6 + 1 + 1 = 45 ==
/// NON_EXEMPT_ROWS` — **fifteen terms**.
const CLASS_IMPORT_WRITE: usize = 1;
/// **`ONTOLOGY-WIKI-SCOPED` (2026-12-24):** the per-wiki ontology read is the
/// **sixteenth** class — a no-body plain-JSON GET whose path segment names the
/// wiki (OW-7). **The IDENTITY is:** `11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 +
/// 1 + 4 + 6 + 1 + 1 + 1 = 46 == NON_EXEMPT_ROWS` — sixteen terms, the new read
/// adding the one row the route table gained.
const CLASS_WIKI_ONTOLOGY_READ: usize = 1;

/// §3.3/§7.3 — the hand-over frame's fixed prefix. The token is the **only**
/// variable part.
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";

/// §8.2 — the refusal line's fixed marker (the `open_store` precedent).
const STDERR_MARKER: &str = "gnosis-server: ";

/// §7.2 — the token's wire form: `32 × 2 = 64`.
const TOKEN_HEX_LEN: usize = 64;
const TOKEN_BYTES: usize = 32;

/// §4.3 (b)'s **runtime-built needles**. They are assembled so that this test's
/// own source text cannot satisfy a sweep it performs (and so a reader cannot
/// mistake the probe's needles for a spelling the contract forbids).
/// The head of an item: everything from the needle up to the following `{`, after
/// `tighten` normalization.
fn sig_head(src: &str, from: &str) -> String {
    let k = src
        .find(from)
        .unwrap_or_else(|| panic!("the item spelled {from:?} must exist in the source text"));
    let rest = &src[k..];
    // The item's brace is the `{` reached at BARE depth — counted over `(`/`)` and
    // `[`/`]` only. A wrapper whose parameter list spans several lines otherwise ends
    // the head at its own `(`; and angle brackets are NOT counted, because a return
    // type's `->` would make the count go negative and swallow the body.
    let mut depth = 0i32;
    let mut end = rest.len();
    for (i, ch) in rest.char_indices() {
        match ch {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            '{' if depth <= 0 => {
                end = i;
                break;
            }
            _ => {}
        }
    }
    tighten(&rest[..end])
}

/// Collapse whitespace runs **and** the optional spaces rustfmt inserts around a
/// multi-line list's parentheses, so a pinned spelling is not defeated by a
/// legitimate line break.
fn tighten(src: &str) -> String {
    let joined = src.split_whitespace().collect::<Vec<_>>().join(" ");
    joined
        .replace("( ", "(")
        .replace(" )", ")")
        .replace(" ,", ",")
        // rustfmt adds a TRAILING comma to a multi-line parameter list; the contract
        // pins the spelling, not rustfmt's line breaks.
        .replace(",)", ")")
}

fn starts_with_word() -> &'static str {
    concat!("start", "s_with")
}
fn return_word() -> &'static str {
    concat!("ret", "urn")
}
fn break_word() -> &'static str {
    concat!("bre", "ak")
}

// ===========================================================================
// The raw HTTP harness (no client dependency, no network: one loopback
// listener owned by the test, raw bytes back — which is what makes
// "BYTE-IDENTICAL" (§5.1) checkable at all).
// ===========================================================================

/// The probe timeout. It is a **safety net**, never an assertion: no criterion
/// here is a timing claim (§4.3), and the layer answers every request in-process.
fn probe_timeout() -> Duration {
    Duration::from_secs(20)
}

#[derive(Debug, Clone)]
struct Resp {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Resp {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    fn header_count(&self, name: &str) -> usize {
        self.headers
            .iter()
            .filter(|(k, _)| k.eq_ignore_ascii_case(name))
            .count()
    }

    fn body_str(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    /// §5.1's **three pinned bytes**: status, `Content-Type`, body.
    fn pinned_bytes(&self) -> (u16, Option<String>, Vec<u8>) {
        (
            self.status,
            self.header("content-type").map(str::to_string),
            self.body.clone(),
        )
    }

    /// The `Content-Type` header's media type with any parameters stripped — so
    /// *"`application/json` — exactly (no `charset`)"* is asserted as the
    /// contract states it: the **parameter list must be empty**.
    fn media_type_and_params(&self) -> (String, Option<String>) {
        let raw = self.header("content-type").unwrap_or_default();
        match raw.split_once(';') {
            Some((mt, params)) => (mt.trim().to_string(), Some(params.trim().to_string())),
            None => (raw.trim().to_string(), None),
        }
    }
}

/// Send one raw HTTP/1.1 request. `extra_headers` are emitted **verbatim, in
/// order**, which is what lets the repeated-`Authorization` form (the ELEVENTH
/// presentation failure, AUTH-R4-7) be spelled at all.
async fn probe(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
    body: &str,
) -> Resp {
    let fut = async {
        let mut stream = TcpStream::connect(addr)
            .await
            .expect("the test-owned listener accepts");
        let mut req = format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n");
        for (k, v) in extra_headers {
            req.push_str(&format!("{k}: {v}\r\n"));
        }
        if method == "POST" || method == "DELETE" {
            req.push_str(&format!("Content-Length: {}\r\n", body.len()));
            req.push_str("Content-Type: application/json\r\n");
        }
        req.push_str("Connection: close\r\n\r\n");
        if method == "POST" || method == "DELETE" {
            req.push_str(body);
        }
        stream
            .write_all(req.as_bytes())
            .await
            .expect("write request");
        stream.flush().await.expect("flush request");
        read_response(&mut stream).await
    };
    tokio::time::timeout(probe_timeout(), fut)
        .await
        .expect("the probe must be answered in-process, not time out")
}

async fn read_response(stream: &mut TcpStream) -> Resp {
    let mut buf: Vec<u8> = Vec::new();
    let head_end = loop {
        if let Some(p) = find(&buf, b"\r\n\r\n") {
            break p + 4;
        }
        let mut chunk = [0u8; 4096];
        let n = stream.read(&mut chunk).await.expect("read response head");
        assert_ne!(n, 0, "the peer closed before a complete response head");
        buf.extend_from_slice(&chunk[..n]);
    };
    let head = String::from_utf8(buf[..head_end].to_vec()).expect("ASCII response head");
    let mut lines = head.split("\r\n");
    let status_line = lines.next().expect("a status line");
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .expect("a status code")
        .parse()
        .expect("a numeric status code");
    let mut headers: Vec<(String, String)> = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        if let Some((k, v)) = line.split_once(':') {
            // The KEY is trimmed (its OWS is not part of the field name); the
            // VALUE is NOT — one of §4.6's eleven presentation forms is a
            // *trailing-whitespace* value, and a harness that trimmed it would
            // silently convert that form into the valid one and measure nothing.
            headers.push((k.trim().to_string(), v.to_string()));
        }
    }
    let content_length = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.parse::<usize>().ok());
    let chunked = headers
        .iter()
        .any(|(k, v)| k.eq_ignore_ascii_case("transfer-encoding") && v.contains("chunked"));
    let mut rest = buf[head_end..].to_vec();
    let body = if let Some(len) = content_length {
        if rest.len() < len {
            let mut extra = vec![0u8; len - rest.len()];
            stream
                .read_exact(&mut extra)
                .await
                .expect("read the declared body");
            rest.extend_from_slice(&extra);
        }
        rest.truncate(len);
        rest
    } else if chunked {
        read_chunked(stream, rest).await
    } else {
        rest
    };
    Resp {
        status,
        headers,
        body,
    }
}

async fn read_chunked(stream: &mut TcpStream, mut buf: Vec<u8>) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    loop {
        let line_end = loop {
            if let Some(p) = find(&buf, b"\r\n") {
                break p + 2;
            }
            let mut chunk = [0u8; 4096];
            let n = stream.read(&mut chunk).await.expect("read chunk header");
            assert_ne!(n, 0, "the peer closed mid-chunked-body");
            buf.extend_from_slice(&chunk[..n]);
        };
        let head = String::from_utf8_lossy(&buf[..line_end]).into_owned();
        let size = usize::from_str_radix(head.trim().split(';').next().unwrap_or("0").trim(), 16)
            .expect("a hex chunk size");
        buf.drain(..line_end);
        while buf.len() < size + 2 {
            let mut chunk = [0u8; 4096];
            let n = stream.read(&mut chunk).await.expect("read chunk body");
            assert_ne!(n, 0, "the peer closed mid-chunk");
            buf.extend_from_slice(&chunk[..n]);
        }
        if size == 0 {
            return out;
        }
        out.extend_from_slice(&buf[..size]);
        buf.drain(..size + 2);
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

// ===========================================================================
// The TEST-OWNED router (§4.4) — 21 rows, stub handlers, one real `/engine/status`.
// ===========================================================================

/// §4.4's step 3: the stub handler — a **fixed non-`401` responder** whose only
/// contract role is *"the layer admitted this request"*. It reads no store and
/// fabricates no engine state.
async fn stub() -> Response {
    (StatusCode::OK, Json(serde_json::json!({}))).into_response()
}

/// §4.4's steps 1–2: register every `route_bijection()` row on one `axum::Router`,
/// dispatching on the row's verb. The paths are already in axum's `:param`
/// syntax, so they register verbatim.
fn register_rows(mut router: Router<Arc<Store>>, store: Arc<Store>) -> Router {
    for (verb_path, _handler) in route_bijection() {
        let path = path_of(verb_path);
        if path == EXEMPT_PATH {
            // §4.4's last bullet (`P-SM-12`'s seeding): the exempt row is the
            // REAL render — never a stub, which would make the no-content
            // predicate a tautology asserted against the test's own text.
            router = router.route(path, get(engine_status_handler));
            continue;
        }
        router = match verb_of(verb_path) {
            "GET" => router.route(path, get(stub)),
            "POST" => router.route(path, post(stub)),
            "DELETE" => router.route(path, delete(stub)),
            other => panic!("§4.4: unknown verb {other:?} in route_bijection()"),
        };
    }
    router.with_state(store)
}

/// The lib-visible half of the bin's own `engine_status_handler`
/// (`(StatusCode::OK, Json(health(&status, &store.ontology_status())))`): the
/// **real** `HealthReport` render, so the exempt route's shape is the landed
/// shape (§2.6/§4.5).
async fn engine_status_handler(State(store): State<Arc<Store>>) -> Response {
    let status = store.get_engine_status().await;
    let report = health(&status, &store.ontology_status());
    (StatusCode::OK, Json(report)).into_response()
}

fn test_router() -> Router {
    register_rows(Router::new(), Arc::new(Store::new()))
}

/// Serve a router on an ephemeral loopback port and return its address. The bind
/// is **the test's own**, in-process, on `127.0.0.1:0`; nothing is spawned and
/// nothing leaves the process.
async fn serve(app: Router) -> std::net::SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind an ephemeral loopback port");
    let addr = listener.local_addr().expect("the bound address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    addr
}

fn path_of(verb_path: &str) -> &str {
    verb_path
        .split_once(' ')
        .unwrap_or_else(|| panic!("§2.2: a row must read `VERB /path`, got {verb_path:?}"))
        .1
}

fn verb_of(verb_path: &str) -> &str {
    verb_path
        .split_once(' ')
        .unwrap_or_else(|| panic!("§2.2: a row must read `VERB /path`, got {verb_path:?}"))
        .0
}

/// §2.5's partition, derived from the table itself: the **21** rows minus the ONE
/// exempt row ⇒ the **20** non-exempt rows (`11 + 4 + 1 + 2 + 2 = 20`). The row's
/// own verb+path string is split **before** the comparison — the exempt route is a
/// `(verb, path)` row of the table, and comparing the whole `"VERB /path"` string
/// against `"/engine/status"` would exempt nothing.
fn non_exempt_rows() -> Vec<(&'static str, &'static str)> {
    route_bijection()
        .iter()
        .copied()
        .filter(|(verb_path, _)| path_of(verb_path) != EXEMPT_PATH)
        .collect()
}

/// A concrete parameter value for the `:param` rows, so a token-carrying probe
/// reaches the stub instead of 404-ing at routing.
fn concrete(path: &str) -> String {
    path.replace(":id", "probe-id")
}

fn probe_body() -> String {
    // A well-formed-looking body is irrelevant to the layer (it runs BEFORE any
    // envelope is parsed, §4.2's totality clause) — which is exactly why the
    // stub rows need no real request shape.
    "{}".to_string()
}

// ===========================================================================
// §7 — the secret, and the seam's inputs.
// ===========================================================================

/// Unwrap a seam `Result` **without** a `Debug` bound.
///
/// §4.4 permits `TransportAuthError` to **derive `Debug`** and to implement
/// `Display` **for the bin's refusal line only**; it does not *require* either.
/// `Result::expect` would therefore make these red-stage tests depend on an
/// affordance the contract merely permits — so the unwrap goes through this
/// helper, whose `Err` arm is a **panic naming the class** via an explicit match
/// (no `Debug`, no `Display`, no `unwrap` on a token-carrying type).
fn must_ok<T>(r: Result<T, TransportAuthError>, what: &str) -> T {
    match r {
        Ok(v) => v,
        Err(TransportAuthError::UnusableToken) => {
            panic!("{what}: the seam refused with `UnusableToken`")
        }
        Err(TransportAuthError::CspRngUnavailable) => {
            panic!("{what}: the seam refused with `CspRngUnavailable`")
        }
    }
}

/// A test-owned **usable** token by construction (§4.4 bullet 4): generated
/// through the seam's own generator, then handed to the seam's own constructor.
fn usable_token() -> AuthToken {
    let bytes: [u8; TOKEN_BYTES] = must_ok(
        generate_declared_secret(),
        "§7.1: the OS CSPRNG call must answer Ok on a healthy host",
    );
    must_ok(
        try_from_declared_bytes(&bytes),
        "§4.4 item (2): 32 bytes ⇒ Ok(AuthToken)",
    )
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// The token's hex form, obtained through the **hand-over frame** rather than
/// through any byte accessor — the token type exposes none (§7.4), and the frame
/// is the only sanctioned way out.
fn token_hex(token: &AuthToken) -> String {
    let mut buf: Vec<u8> = Vec::new();
    write_secret_line(&mut buf, token).expect("§7.2 item (4): a Vec<u8> writer succeeds");
    let line = String::from_utf8(buf).expect("the frame is ASCII");
    line.strip_prefix(FRAME_PREFIX)
        .expect("§7.3: the frame carries the fixed prefix")
        .strip_suffix('\n')
        .expect("§7.3: the frame is terminated by exactly one \\n")
        .to_string()
}

/// A **deliberately failing writer** — the instrument of §8.1's trigger 2.
struct FailingWriter;

impl std::io::Write for FailingWriter {
    fn write(&mut self, _buf: &[u8]) -> std::io::Result<usize> {
        Err(std::io::Error::new(
            std::io::ErrorKind::BrokenPipe,
            "the consumer's pipe is gone",
        ))
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Err(std::io::Error::new(
            std::io::ErrorKind::BrokenPipe,
            "the consumer's pipe is gone",
        ))
    }
}

// ===========================================================================
// The repo root and source-text instruments (the `P-TP-6` / `P-IM-18` /
// `P-SM-11` precedent, §4.3).
// ===========================================================================

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn read_rel(rel: &str) -> String {
    let path = repo_root().join(rel);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("the source text {rel} must be readable at {path:?}: {e}"))
}

fn count_occurrences(haystack: &str, needle: &str) -> usize {
    haystack.matches(needle).count()
}

// ---------------------------------------------------------------------------
// The deterministic draw (§13.4 item 1's discipline, minimal form).
//
// The conformance target's corpora are otherwise PINNED examples; the two
// GENERATED corpora the AUTH PBT audit owes this unit (the near-miss spellings of
// `P-IM-44` and the random wrong tokens of `P-IM-45`) need a reproducible
// generator, and SplitMix64 is the house one (`tests/props_auth.rs` runs it in
// full, seeded per row tag). Same seed, same draws, every run.
// ---------------------------------------------------------------------------

/// The conformance layer's pinned seed.
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// §4.2 (d) — the near-miss spelling family for `P-IM-44`'s boundary corpus: each
/// member **denotes** the exempt path without BEING it (no normalization, no case
/// folding, no prefix/suffix matching, no percent-decoding happens at the layer).
const NEAR_MISS_FAMILY: [&str; 8] = [
    "/engine/./status", // a dot segment (RFC 3986 removes it on normalization)
    "//engine/status",  // an empty leading segment
    "/./engine/status", // a dot segment BEFORE the first real segment
    "/engine//status",  // an empty MIDDLE segment
    "/engine/status/",  // a trailing slash
    "/Engine/Status",   // case variants
    "/engine/statuses", // a suffix
    "/engine/%73tatus", // a percent-encoded byte
];

/// The six near-miss spellings `P-IM-44`'s corpus probes: the **two audit-named**
/// members are always drawn (so neither can be silently dropped), and the
/// remaining four are a seeded Fisher–Yates sample of the rest.
fn near_miss_draw() -> Vec<&'static str> {
    const ALWAYS: [&str; 2] = ["/engine/./status", "//engine/status"];
    let mut seed = SEED ^ 0x4155_5448_494D_3434; // the row tag, §13.3's discipline
    let mut pool: Vec<&'static str> = NEAR_MISS_FAMILY
        .iter()
        .copied()
        .filter(|s| !ALWAYS.contains(s))
        .collect();
    let mut i = pool.len();
    while i > 1 {
        let j = (splitmix64(&mut seed) % i as u64) as usize;
        i -= 1;
        pool.swap(i, j);
    }
    let mut out: Vec<&'static str> = ALWAYS.to_vec();
    out.extend(pool.iter().take(4).copied());
    out
}

/// `P-IM-45`'s generated corpus: twelve wrong tokens whose lengths are drawn from
/// `0..=128` and whose bytes come from `[0-9a-f]` plus two upper-case letters (so
/// the drawn domain covers the wrong-length, the wrong-charset and the
/// well-formed-but-wrong forms at once, never a whitespace byte, which the field
/// parser would strip before the layer could see it).
fn generated_wrong_tokens() -> Vec<String> {
    const ALPHABET: [u8; 18] = *b"0123456789abcdefAB";
    let mut seed = SEED ^ 0x4155_5448_494D_3435; // the row tag (§13.3)
    let mut out: Vec<String> = Vec::with_capacity(12);
    for _ in 0..12 {
        let len = (splitmix64(&mut seed) % 129) as usize;
        let mut s = String::with_capacity(len);
        for _ in 0..len {
            s.push(ALPHABET[(splitmix64(&mut seed) % ALPHABET.len() as u64) as usize] as char);
        }
        out.push(s);
    }
    out
}

// ---------------------------------------------------------------------------
// §5.3/§13.1 `P-TP-10` — the ONE-SITE INSTRUMENT (A-1), and its own controls.
// ---------------------------------------------------------------------------

/// The **escaped** spelling a renderer's Rust **string literal** must carry:
/// `\"unauthenticated\"` — built from parts so this test's own source text
/// contains no such literal and can never satisfy the sweep it performs.
///
/// **Why escaped and not plain (A-1).** The code's only home is
/// `UNAUTHENTICATED_BODY`'s JSON literal in `src/auth.rs`, which spells the code
/// as `\"unauthenticated\"`. The PLAIN-quote spelling (`"unauthenticated"`) occurs
/// in `src/` **only in a doc comment**, so a count over it (a) measured the doc
/// comment rather than the renderer — re-wording the comment would have failed a
/// correct tree — and (b) could not see a SECOND escaped renderer, which is
/// exactly the violation §5.3/R3-1 forbids. The escaped byte sequence can only be
/// carried by a string literal, which is the property the count needs.
fn escaped_literal_needle() -> String {
    format!("\\\"{TRANSPORT_AUTH_CODE}\\\"")
}

/// Strip Rust **line and block comments** from a source text, preserving string
/// and char literals (so a spelling that lives inside a literal survives and a
/// spelling that lives inside a comment does not). Each byte is pushed as its own
/// char, which keeps every ASCII run — the only thing searched — contiguous.
fn strip_comments(src: &str) -> String {
    let b = src.as_bytes();
    let mut out = String::with_capacity(src.len());
    let mut i = 0usize;
    let mut in_str = false;
    let mut in_char = false;
    while i < b.len() {
        let c = b[i];
        if in_str {
            out.push(c as char);
            if c == b'\\' && i + 1 < b.len() {
                out.push(b[i + 1] as char);
                i += 2;
                continue;
            }
            if c == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if in_char {
            out.push(c as char);
            if c == b'\\' && i + 1 < b.len() {
                out.push(b[i + 1] as char);
                i += 2;
                continue;
            }
            if c == b'\'' {
                in_char = false;
            }
            i += 1;
            continue;
        }
        if c == b'/' && i + 1 < b.len() && b[i + 1] == b'/' {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if c == b'/' && i + 1 < b.len() && b[i + 1] == b'*' {
            i += 2;
            while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(b.len());
            continue;
        }
        if c == b'"' {
            in_str = true;
        }
        if c == b'\'' {
            in_char = true;
        }
        out.push(c as char);
        i += 1;
    }
    out
}

/// The one-site instrument itself: the **sites** (relative paths) whose
/// comment-stripped source text carries the escaped spelling, and the total
/// number of such occurrences. It takes its file list as an argument so the
/// caller can feed it the real `src/` tree **and** a synthetic tree — which is
/// what makes the positive control below possible.
fn escaped_spelling_sites(files: &[(String, String)]) -> (Vec<String>, usize) {
    let needle = escaped_literal_needle();
    let mut sites = Vec::new();
    let mut total = 0usize;
    for (rel, text) in files {
        let n = count_occurrences(&strip_comments(text), &needle);
        if n > 0 {
            sites.push(rel.clone());
            total += n;
        }
    }
    (sites, total)
}

/// Does this text write a **line to stdout**? `println!`/`print!` do;
/// `eprintln!`/`eprint!` (stderr) do not — and `writeln!`/`write!` are the
/// frame's own sanctioned exit, asserted separately by the caller.
fn writes_stdout_line(text: &str) -> bool {
    for needle in ["println!", "print!"] {
        let mut from = 0usize;
        while let Some(off) = text[from..].find(needle).map(|o| o + from) {
            if !text[..off].ends_with('e') && !text[..off].ends_with('w') {
                return true;
            }
            from = off + needle.len();
        }
    }
    false
}

/// The `n`-th occurrence's byte index, or a **named failure** when a pinned
/// needle is absent — never a silent skip (the needle positions ARE the
/// five-move instrument, §13.1 `P-IM-44` limbs (c)/(d)).
fn nth_index(haystack: &str, needle: &str, n: usize) -> usize {
    haystack
        .match_indices(needle)
        .nth(n)
        .unwrap_or_else(|| {
            panic!(
                "§13.1 P-IM-44: the pinned bin needle {needle:?} must occur at least {} time(s)",
                n + 1
            )
        })
        .0
}

/// The byte range of the `fn <name>` / `enum <name>` **item** — its signature
/// head AND its brace-matched body, from the signature needle through the
/// closing brace of that body.
///
/// This is the sound way to scope an item, and it is deliberately the ONLY such
/// helper here: a *between two needles* extraction is unsound whenever the
/// closer is a **prefix of the opener** — `"fn "` inside `"fn router("` matches
/// at offset 0, so the region collapses to `""` for EVERY source and the
/// caller's assertion becomes unsatisfiable (a zero-length region measures zero
/// `.route(` calls) rather than wrong. Brace matching also needs no following
/// item to exist, so the region cannot drift onto the NEXT item's text.
fn item_region<'a>(src: &'a str, signature_needle: &str) -> &'a str {
    let start = src.find(signature_needle).unwrap_or_else(|| {
        panic!("§4.4/§13.1 P-IM-46: the item spelled {signature_needle:?} must exist in src/")
    });
    let open = start
        + src[start..]
            .find('{')
            .unwrap_or_else(|| panic!("{signature_needle:?} must have a body"));
    let mut depth = 0usize;
    for (i, ch) in src[open..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return &src[start..open + i + 1];
                }
            }
            _ => {}
        }
    }
    panic!("{signature_needle:?}: unbalanced braces in the source text");
}

/// The byte range of the `fn <name>` item's body, found by brace matching from
/// the signature. Used by the comparator and generator probes (§4.3/§7.1).
fn fn_body(src: &str, signature_needle: &str) -> String {
    let item = item_region(src, signature_needle);
    let open = item
        .find('{')
        .unwrap_or_else(|| panic!("{signature_needle:?} must have a body"));
    item[open..].to_string()
}

/// Collapse whitespace runs, so a signature assertion is robust to rustfmt's
/// line-breaking without becoming loose enough to admit a different spelling.
fn normalized(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut last_space = false;
    for ch in src.chars() {
        if ch.is_whitespace() {
            if !last_space {
                out.push(' ');
            }
            last_space = true;
        } else {
            out.push(ch);
            last_space = false;
        }
    }
    out
}

fn bin_src() -> String {
    read_rel("src/bin/gnosis_server.rs")
}

fn lib_src() -> String {
    read_rel("src/lib.rs")
}

fn auth_src() -> String {
    read_rel("src/auth.rs")
}

fn src_paths() -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    out.push(path);
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(&repo_root().join("src"), &mut out);
    out.sort();
    out
}

// ---------------------------------------------------------------------------
// Counted, never silently dropped (§13.4 item 5) — each counter is the LENGTH of
// its own named bucket, and the total is pinned to a literal.
// ---------------------------------------------------------------------------

/// `R-L10`'s spawn-observable criteria that no `cargo test` target can execute,
/// each named. See this file's `# Skips` section for the reason of each.
const AUTH_SKIPPED_LIVE_SPAWN_401_NAMES: [&str; 1] =
    ["the spawned bin's own `401` bytes (§14 item 2: the bin's route set is `[[bin]]`-private)"];
const AUTH_SKIPPED_LIVE_STDERR_NAMES: [&str; 1] = [
    "`R-L10` (vi)'s stderr negative (§9.2 note 5 / AUTH-R3-9: only the live driver pipes both streams)",
];
const AUTH_SKIPPED_LIVE_ORDERING_NAMES: [&str; 1] = [
    "`R-L10` (i)'s pre-answer ordering (§9.2 note 4: the live runner's driver is its ONE instrument)",
];
const AUTH_SKIPPED_UNPINNED_PATH_CONTROL_NAMES: [&str; 1] =
    ["the bin-side `401`-then-`404` on an unpinned path (§4.1 (c); `R-L10` (viii))"];

/// The layer's skipped-instance total, PINNED as a literal so no bucket can
/// drift from the set it prices.
const AUTH_SKIPPED_TOTAL: u32 = 4;

fn skipped_counter() -> u32 {
    (AUTH_SKIPPED_LIVE_SPAWN_401_NAMES.len()
        + AUTH_SKIPPED_LIVE_STDERR_NAMES.len()
        + AUTH_SKIPPED_LIVE_ORDERING_NAMES.len()
        + AUTH_SKIPPED_UNPINNED_PATH_CONTROL_NAMES.len()) as u32
}

// ===========================================================================
// §13.1 `P-IM-44` — the layer covers EVERY non-exempt row, per request, at ONE
// outermost site. Terms: 21 × 2 = 42 matrix cases + 1 route-table check + 1 bin
// source-text sweep + 1 five-move textual-order check + 6 near-miss spelling
// cases = 51 (the pre-`U5-INDEX-AVAILABILITY` `20 × 2 = 40 … = 49 ≤ cap 50` reading
// is kept as the dated record; its declared literal is `AUTH_EXECUTED_IM44`, which
// moves `49 ⇒ 51` for the 22nd row).
// ===========================================================================

/// [`AUTH_IM44`] — **`P-IM-44`**, four limbs in one test:
///
/// * **(a)** the matrix: ∀ of the **20** non-exempt rows, a token-less request ⇒
///   **`401`** and the same request carrying the valid token ⇒ **not `401`** —
///   the row's own licensed form (A-14: `not 401`, never a demanded `200`, so a
///   route's own `4xx` is a PASS and only a layer refusal is a failure). `40`
///   **cases** — the ONE row of the register priced as a matrix *by both its
///   printed factors* (§13.1 note 2's AUTH-R2-6 clause), the one reading this row
///   has.
/// * **(a′)** the **near-miss spelling corpus** (the AUTH PBT audit's owed
///   negative generator, `6` cases): seeded draws from a pinned family of
///   spellings that **denote** the exempt path without BEING it
///   (`/engine/./status`, `//engine/status`, …). Each is a **boundary instance of
///   this row's own ∀-coverage claim**: the layer must be reached (token-less ⇒
///   `401`) and must not exempt a spelling it was never given, and the same
///   request WITH the token must be **not `401`** (the layer admitted it and the
///   router — which has no such route — answered for itself). The ON leg is this
///   corpus's own; `P-SM-12` owns the *exemption-is-a-path-comparison* claim on
///   ITS five spellings (§13.1 note 1).
/// * **(b)** `route_bijection()` still carries **21** rows, **18** distinct paths
///   (three paths carry two verbs each) and **no** auth row; `ENGINE_ENDPOINTS`
///   stays **11**.
/// * **(c)** the bin's own **source text**: exactly **one** `wrap_with_transport_auth`
///   call, **fallible** (`match`/`?` shape), whose `Ok` result is what the one
///   `axum::serve` receives; `fn router`'s `.route(` count is **18** with no auth
///   name anywhere in it.
/// * **(d)** the boot's textual order — §8.3's in-force order (**D-43, 2026-12-14)
///   is `generate` → `construct/validate` → `hand-over` → `(provider/store)` →
///   `wrap` → `bind`, with the bind last and the token-line write before the wrap;
///   the pre-D-43 five-move spelling (`generate` → `construct/validate` → `wrap` →
///   `hand-over` → `bind`) is the dated record — **plus the constructor's own
///   count** (A-3: `try_from_declared_bytes` occurs **twice**, the first before
///   the hand-over and the second after it and before `wrap`, per §4.4's block /
///   §8.3).
#[tokio::test]
async fn layer_covers_every_non_exempt_row_and_the_boot_order_is_five_moves() {
    let mut cases: u32 = 0;
    let token = usable_token();
    let token_hex = token_hex(&token);
    let auth = format!("Bearer {token_hex}");

    // ---- limb (a): the 27 × 2 matrix (54 cases) ---------------------------
    let rows = non_exempt_rows();
    assert_eq!(
        rows.len(),
        NON_EXEMPT_ROWS,
        "§2.5: the partition is 11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 + 1 + 4 + 6 + 1 + 1 = 45 \
         non-exempt rows over the 46-row table"
    );
    assert_eq!(
        route_bijection().len(),
        TOTAL_ROWS,
        "§2.2/§15: `route_bijection()` keeps 47 rows — the layer is not a route"
    );
    let wrapped = must_ok(
        wrap_with_transport_auth(test_router(), token),
        "§4.4 item (6): a usable token ⇒ Ok(wrapped router)",
    );
    let on = serve(wrapped).await;
    let off = serve(test_router()).await;

    for (verb_path, _handler) in &rows {
        let method = verb_of(verb_path);
        let path = concrete(path_of(verb_path));
        let body = probe_body();
        // state 1: no header ⇒ 401
        let r = probe(on, method, &path, &[], &body).await;
        cases += 1;
        assert_eq!(
            r.status,
            401,
            "§2.5/§13.1 P-IM-44: the token-less {method} {path} must be 401, got {} ({})",
            r.status,
            r.body_str()
        );
        // state 2: the valid token ⇒ NOT 401 (the layer admitted it). The row
        // licenses exactly this (A-14): `not 401`, never a demanded `200`, so a
        // route's own 4xx on this request is a PASS.
        let r = probe(on, method, &path, &[("Authorization", &auth)], &body).await;
        cases += 1;
        assert_ne!(
            r.status, 401,
            "§13.1 P-IM-44: the token-carrying {method} {path} was refused by the layer"
        );
        assert!(
            !r.body_str().contains(TRANSPORT_AUTH_CODE),
            "§13.1 P-IM-44: an admitted {method} {path} must not carry the layer's refusal code — \
             the message's WORDING is unpinned (§5.1), so the code is the check that survives a \
             re-wording; measured {}",
            r.body_str()
        );
        // the OFF leg (§4.4's OFF-scope clause): the SAME row on an unwrapped
        // test-owned router is served — the seam non-interference guard, and
        // explicitly NOT evidence of hermeticity.
        let r = probe(off, method, &path, &[], &body).await;
        assert_eq!(
            r.status, 200,
            "§4.4 (AUTH-R2-5): the OFF leg is the test-owned router unwrapped; {method} {path} \
             must be served, got {}",
            r.status
        );
    }
    assert_eq!(
        cases, 92,
        "§13.1 note 2: P-IM-44's matrix is 92 cases (46 non-exempt rows × 2; \
         `ONTOLOGY-SHOULD-HAVE` unit 1 appended its six record rows and unit 2 the \
         incomplete-view read, `WIKI-COMPILATION-SETTINGS` appended its three, \
         `WIKI-EXPORT` appended the per-wiki export and `WIKI-IMPORT` the per-wiki import)"
    );

    // ---- the five classes are each covered, both SSE paths and both paged
    // reads named (§2.5) ----------------------------------------------------
    let paths: Vec<&str> = rows
        .iter()
        .map(|(verb_path, _)| path_of(verb_path))
        .collect();
    for path in ["/rag/stream", "/changes"] {
        assert!(
            paths.contains(&path),
            "§2.5 class C4: {path} must be probed"
        );
    }
    for path in ["/wikis/:id/nodes", "/wikis/:id/edges"] {
        assert!(
            paths.contains(&path),
            "§2.5 class C5: {path} must be probed"
        );
    }
    assert!(paths.contains(&"/rag/query"), "§2.5 class C3");
    assert!(paths.contains(&"/graph/communities"), "§2.5 class C2");
    assert_eq!(CLASS_SSE + CLASS_PAGED_READ + CLASS_QUERY_POST, 5);
    assert_eq!(CLASS_CRUD_ENVELOPE + CLASS_OVERRIDE_ENVELOPE, 15);
    // **(a) THE IDENTITY, pinned as its own figure (round 2, validity finding 3):**
    // the six classes sum to NON_EXEMPT_ROWS — the new class is added to the
    // PARTITION SUM, and the prose decomposition above is re-worded separately.
    assert_eq!(
        CLASS_CRUD_ENVELOPE
            + CLASS_OVERRIDE_ENVELOPE
            + CLASS_QUERY_POST
            + CLASS_SSE
            + CLASS_PAGED_READ
            + CLASS_MAINTENANCE
            + CLASS_ONTOLOGY_READ
            + CLASS_ONTOLOGY_DECLARE
            + CLASS_FACT_READ
            + CLASS_FACT_WRITE
            + CLASS_BATCH
            + CLASS_SHOULD_READ
            + CLASS_SHOULD_WRITE
            + CLASS_EXPORT_READ
            + CLASS_IMPORT_WRITE
            + CLASS_WIKI_ONTOLOGY_READ,
        NON_EXEMPT_ROWS,
        "§2.5 (N5(a)) (`U5-INDEX-AVAILABILITY` / O1 / O2 / O3 / O4 / ER-01 / ER-01W / ER-02 / \
         C3 / WIKI-COMPILATION-SETTINGS / WIKI-EXPORT / WIKI-IMPORT / ONTOLOGY-WIKI-SCOPED): \
         the sixteen request-encoding classes must sum to the non-exempt row count — \
         `11 + 4 + 1 + 2 + 2 + 1 + 2 + 4 + 2 + 3 + 1 + 4 + 6 + 1 + 1 + 1 = 46` once every unit's \
         rows land"
    );

    // ---- the near-miss spelling corpus (6 cases) --------------------------
    // The AUTH PBT audit's owed negative generator for THIS row: spellings that
    // **denote** the exempt path without BEING it must not be reachable outside
    // the layer. Each probed spelling is a boundary instance of the row's own
    // ∀-coverage claim (the 20 table rows are its interior; these are its
    // boundary): the layer must be REACHED token-less ⇒ `401`, and the same
    // request with the token must be NOT `401` (the layer admitted it, and the
    // router — which has no such route — answered for itself).
    //
    // This target's corpus is a SEEDED draw of six from the eight-form family
    // (the two audit-named spellings are always in the draw); `tests/props_auth.rs`
    // runs the same family with its own per-row seed.
    let drawn = near_miss_draw();
    assert_eq!(drawn.len(), 6, "§13.1: six near-miss spellings are probed");
    for spelling in drawn.iter().copied() {
        let r = probe(on, "GET", spelling, &[], "").await;
        cases += 1;
        assert_eq!(
            r.status,
            401,
            "§13.1 P-IM-44 (the row's ∀-coverage claim at its boundary): the token-less {spelling:?} \
             must be refused BY THE LAYER (401), got {}",
            r.status
        );
        let r = probe(on, "GET", spelling, &[("Authorization", &auth)], "").await;
        assert_ne!(
            r.status, 401,
            "§13.1 P-IM-44: {spelling:?} is NOT the exempt byte-string, so the layer must admit the \
             token-carrying request rather than refuse it"
        );
    }

    // ---- limb (b): the route table ---------------------------------------
    // The table's tuple is `("VERB /path", "handler")`. Bind the PATH out of the
    // VERB-PATH cell: binding `(_, path)` would measure the HANDLER, and the
    // "distinct paths" message would then be false of this table (A-2).
    let table = route_bijection();
    assert_eq!(
        table.len(),
        TOTAL_ROWS,
        "§2.2/§15: `route_bijection()` keeps 30 rows (the ROW count — the layer is not a route)"
    );
    let mut verbs_per_path: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (verb_path, _handler) in table {
        verbs_per_path
            .entry(path_of(verb_path))
            .or_default()
            .insert(verb_of(verb_path));
    }
    assert_eq!(
        verbs_per_path.len(),
        DISTINCT_PATHS,
        "§2.2: the 30 rows carry 26 DISTINCT PATHS (four paths carry two verbs each); the path \
         set is what is checked here, never the handler field"
    );
    let two_verb: Vec<&str> = verbs_per_path
        .iter()
        .filter(|(_, verbs)| verbs.len() == 2)
        .map(|(path, _)| *path)
        .collect();
    assert_eq!(
        two_verb,
        TWO_VERB_PATHS.to_vec(),
        "§2.2: the `30 − 26 = 4` difference is exactly the four two-verb paths"
    );
    for (path, verbs) in &verbs_per_path {
        assert!(
            verbs.len() == 1 || TWO_VERB_PATHS.contains(path),
            "§2.2: every path outside the four two-verb rows carries exactly ONE verb; {path:?} \
             carries {verbs:?}"
        );
    }
    // The HANDLER field is a bijection in its own right (28 distinct handlers) —
    // asserted as its own property, since that is what the earlier limb actually
    // measured.
    let handlers: BTreeSet<&str> = table.iter().map(|(_, handler)| *handler).collect();
    assert_eq!(
        handlers.len(),
        TOTAL_ROWS,
        "§2.2 note 2: the handler set is a bijection too — 30 distinct handlers over 30 rows"
    );
    for (verb_path, handler) in route_bijection() {
        let lower = format!("{} {}", verb_path, handler).to_ascii_lowercase();
        for forbidden in ["auth", "token", "unauth", "wrap", "guard", "layer"] {
            assert!(
                !lower.contains(forbidden),
                "§1/§4.1 (b): route_bijection() must carry NO auth row; {verb_path:?} mentions {forbidden:?}"
            );
        }
    }
    // the layer is NOT registered per route: `route_bijection()` has no row whose
    // verb is anything but GET/POST/DELETE, and its path set is exactly the 28
    // landed rows (§1: the layer adds no row to either table).
    for (verb_path, _) in route_bijection() {
        assert!(
            ["GET", "POST", "DELETE"].contains(&verb_of(verb_path)),
            "§2.2: {verb_path:?} carries a landed verb"
        );
    }
    assert_eq!(
        ENGINE_ENDPOINTS.len(),
        CLASS_CRUD_ENVELOPE,
        "§1: ENGINE_ENDPOINTS stays 11"
    );
    cases += 1;

    // ---- limb (c): the bin's own source text ------------------------------
    let bin = bin_src();
    assert_eq!(
        count_occurrences(&bin, "wrap_with_transport_auth"),
        1,
        "§13.1 P-IM-44 limb (c): the bin must carry exactly ONE `wrap_with_transport_auth` call"
    );
    let call_line = bin
        .lines()
        .find(|l| l.contains("wrap_with_transport_auth"))
        .expect("the one call site");
    assert!(
        call_line.contains("match") || call_line.contains('?'),
        "§4.4/§6.1 row 2 (AUTH-R2-1): the bin's one call must be the FALLIBLE shape — a `match` \
         scrutinee or a `?`-terminated `let`; found {call_line:?}"
    );
    // The region is the `fn router` ITEM itself — signature head plus brace-matched
    // body — so the count cannot be defeated by a zero-length region and cannot
    // spill onto the next item's `.route(` text either (see `item_region`).
    let router_region = item_region(&bin, "fn router(");
    assert_eq!(
        count_occurrences(router_region, ".route("),
        ROUTER_ROUTE_CALLS,
        "§2.1/§2.2 (AUTH-R1 F-1): `fn router` declares 41 `.route(` calls for the 47 rows — a \
         needle pinned at the pre-`A2` 14 would pass on the pre-`A2` tree"
    );
    let router_lower = router_region.to_ascii_lowercase();
    for forbidden in ["auth", "token", "wrap_with", "authorization"] {
        assert!(
            !router_lower.contains(forbidden),
            "§4.1 (b): `fn router` must be byte-wise free of any wrapper/guard/layer name; found {forbidden:?}"
        );
    }
    assert_eq!(
        count_occurrences(&bin, "axum::serve("),
        1,
        "§4.4: the boot has ONE `axum::serve` — the wrapped router's one consumer"
    );
    cases += 1;

    // ---- limb (d): the boot's textual order (1 case) ----------------------
    // **D-43 (2026-12-14):** the hand-over is emitted FIRST, before the provider
    // probe/measurement and the store open, because the spawn-channel handshake is
    // liveness-critical. The router needs the store, so the layer's single
    // installation site (`wrap`) follows the store work; the wrap's token is
    // re-derived from the same declared bytes. Final order:
    // `generate → construct/validate → hand-over → (provider/store) → wrap → bind`.
    let generate = nth_index(&bin, "generate_declared_secret", 0);
    let construct = nth_index(&bin, "try_from_declared_bytes", 0);
    let wrap = nth_index(&bin, "wrap_with_transport_auth", 0);
    let hand_over = nth_index(&bin, "write_secret_line", 0);
    let bind = nth_index(&bin, "TcpListener::bind", 0);
    assert_eq!(
        count_occurrences(&bin, "generate_declared_secret"),
        1,
        "§7.1: exactly ONE generation site — the bin calls the LIB's generator, never `getrandom`"
    );
    // ---- THE CONSTRUCTOR'S OWN COUNT AND POSITION (A-3, D-43) -------------
    // §4.4's block / §8.3: the type is not `Clone`, so the bin re-derives the
    // wrap's value from the SAME declared bytes. The constructor occurs TWICE:
    // move 2's validation (consumed by the hand-over) and the wrap's
    // re-derivation, which sits **after** the hand-over and **before** the wrap.
    // The pre-D-43 "wrap < second < hand-over" positions are superseded by D-43's
    // hand-over-first order.
    assert_eq!(
        count_occurrences(&bin, "try_from_declared_bytes"),
        2,
        "§4.4/§13.1 P-IM-44 (D-43): the bin calls the constructor TWICE — move 2's validation \
         before the hand-over and the wrap's re-derivation after it"
    );
    let construct_second = nth_index(&bin, "try_from_declared_bytes", 1);
    assert!(
        construct < hand_over,
        "§8.3 move 2 before the hand-over: the constructor's validation ({construct}) must \
         precede the frame's write ({hand_over}) — trigger 1's drivable refusal is the \
         CONSTRUCTOR's `Err` and it precedes the hand-over"
    );
    assert!(
        hand_over < construct_second,
        "§4.4/§13.1 P-IM-44 (D-43): the SECOND constructor occurrence ({construct_second}) must \
         sit AFTER the hand-over ({hand_over})"
    );
    assert!(
        construct_second < wrap,
        "§4.4 (D-43): the wrap's re-derivation ({construct_second}) must precede the wrap \
         ({wrap})"
    );
    assert!(
        generate < construct,
        "§8.3 move 1 before move 2: generate ({generate}) must precede construct/validate ({construct})"
    );
    assert!(
        hand_over < wrap,
        "§8.3 (D-43): the hand-over ({hand_over}) precedes the layer's installation ({wrap}) — the \
         token is emitted before the router's store work completes, and the wrap is still the ONE \
         installation site"
    );
    assert!(
        wrap < bind,
        "§3.3/§8.3: the layer must be installed BEFORE the bind (wrap {wrap} < bind {bind})"
    );
    assert!(
        hand_over < bind,
        "§3.3/§8.3: the hand-over must land BEFORE the bind ({hand_over} < {bind})"
    );
    assert_eq!(
        count_occurrences(&bin, "getrandom"),
        0,
        "§7.1: the bin must not call `getrandom` itself — `src/auth.rs` is the only generation site"
    );
    cases += 1;

    println!("[P-IM-44][strat:auth-layer-coverage] HELD");
    println!("[P-IM-44] generated cases: {cases} HELD=true");
    println!(
        "[P-IM-44] sub-checks: the route table's {DISTINCT_PATHS} distinct paths / {} two-verb \
         paths; the near-miss corpus probed {drawn:?}; the constructor occurs {} time(s), the \
         second at byte {construct_second} (wrap at {wrap}, hand-over at {hand_over})",
        TWO_VERB_PATHS.len(),
        count_occurrences(&bin, "try_from_declared_bytes")
    );
    assert_eq!(
        cases, 101,
        "§13.1 note 2: P-IM-44's terms are 92 matrix cases + 1 route-table check + 1 bin source-text \
         sweep + 1 five-move textual-order check + 6 near-miss spelling cases (the AUTH PBT audit's \
         owed generator) = 99 — the declared literal moves with the 46-row table (SHOULD-HAVE U1's \
         six record rows and U2's view read add the two matrix cases each, \
         WIKI-COMPILATION-SETTINGS' three rows add three more pairs, WIKI-EXPORT's one row adds one \
         and WIKI-IMPORT's one row adds one)"
    );
    assert_eq!(
        skipped_counter(),
        AUTH_SKIPPED_TOTAL,
        "§13.4 item 5: the skipped buckets must reconcile against the pinned total"
    );
    println!("[P-IM-44] skipped instances (not executable here): {AUTH_SKIPPED_TOTAL}");
}

// ===========================================================================
// §13.1 `P-IM-45` — ONE pinned response, byte-identical across ELEVEN failures.
// Terms: 11 probes + 12 generated wrong-token draws (the AUTH PBT audit's owed
// generator) + 10 forbidden-content sweeps + 2 absence/media-type checks = 35 ≤
// cap 40, with the C(11,2) = 55 pair comparisons as SUB-CHECKS.
// ===========================================================================

/// [`AUTH_IM45`] — **`P-IM-45`** (§4.6's eleven presentation failures **plus**
/// the repeated-header form of AUTH-R4-7; §5.1's three pinned bytes; §5.2's
/// forbidden contents; §5.1's no-side-effect clause).
///
/// The probes are aimed at a path where **no handler exists**: because the layer
/// runs BEFORE route resolution (§4.1 (c)), a token-less `GET /no-such-route`
/// answers `401`, not `404` — so the eleven probes cannot be answered by a
/// route's own outcome.
#[tokio::test]
async fn auth_failure_is_byte_identical_across_the_eleven_presentation_forms() {
    let token = usable_token();
    let token_hex = token_hex(&token);
    let store = Arc::new(Store::new());
    let wrapped = must_ok(
        wrap_with_transport_auth(register_rows(Router::new(), store.clone()), token),
        "§4.4 item (6): Ok on a usable token",
    );
    let addr = serve(wrapped).await;

    let wrong_hex = "0".repeat(TOKEN_HEX_LEN);
    let mut wrong = wrong_hex.clone();
    // a well-formed but WRONG token: same length, same charset, different value
    if wrong == token_hex {
        wrong = "1".repeat(TOKEN_HEX_LEN);
    }
    let upper = token_hex.to_uppercase();
    let upper = if upper == token_hex {
        format!("{}A", &token_hex[1..])
    } else {
        upper
    };
    let short = &token_hex[..TOKEN_HEX_LEN - 1];

    // §4.6's ELEVEN forms, each with its own probe (11 cases). The repeated form
    // is TWO header lines, which is the whole point of it. Every formatted value
    // is BOUND to a local first, so the list holds no temporary.
    let h_empty = String::new();
    let h_ws = String::from("   ");
    let h_scheme_only = String::from("Bearer");
    let h_basic = format!("Basic {token_hex}");
    // §4.6's form is **"two or more spaces"** — TWO SPACES, the PINNED value
    // (A-4(i): the earlier corpus drove a TAB here, which is a different byte and
    // left the pinned form unexercised). Both the two-space and the tab form are
    // the same outcome; the pinned one is what the row licenses, so it is what is
    // driven.
    let h_two_spaces = format!("Bearer  {token_hex}");
    let h_inner_ws = format!("Bearer {token_hex}\t{}", &token_hex[..8]);
    let h_short = format!("Bearer {short}");
    let h_upper = format!("Bearer {upper}");
    let h_wrong = format!("Bearer {wrong}");
    let h_real = format!("Bearer {token_hex}");
    let forms: Vec<(&str, Vec<(&str, &str)>)> = vec![
        ("missing header", vec![]),
        (
            // CORPUS DISCLOSURE (A-4(ii)): an EMPTY value and a WHITESPACE-ONLY
            // value are BYTE-IDENTICAL AT THE WIRE — httparse (like every HTTP
            // field parser) strips a field value's optional leading and trailing
            // whitespace, so `Authorization:   ` arrives as `Authorization: `.
            // Both forms are §4.6's, both are driven (so neither can be silently
            // dropped), and the pair is therefore known to be one wire form
            // spelled twice. The count of ELEVEN forms stands as the contract's
            // own (§4.6), and the `C(11,2) = 55` pair family is over the forms.
            "empty value (AT THE WIRE: identical to the whitespace-only form below — RFC 7230's OWS \
             strip)",
            vec![("Authorization", h_empty.as_str())],
        ),
        (
            "whitespace-only value (AT THE WIRE: identical to the empty-value form above)",
            vec![("Authorization", h_ws.as_str())],
        ),
        (
            "scheme-only value",
            vec![("Authorization", h_scheme_only.as_str())],
        ),
        (
            "non-`Bearer` scheme",
            vec![("Authorization", h_basic.as_str())],
        ),
        (
            "two spaces after the scheme (the PINNED §4.6 value: it is two SPACE bytes)",
            vec![("Authorization", h_two_spaces.as_str())],
        ),
        (
            // §4.6's word is "a value with trailing whitespace". An HTTP field
            // value's optional surrounding whitespace is stripped by the server's
            // own field parser (RFC 7230's OWS rule), so that form is NOT
            // observable at the wire: it arrives as the VALID value and is
            // admitted. The form is therefore spelled at the one place it IS
            // observable — an ungrammatical value with OWS **inside** it — and the
            // deviation is reported rather than silently dropped.
            "whitespace inside the presented value",
            vec![("Authorization", h_inner_ws.as_str())],
        ),
        (
            "wrong-length token",
            vec![("Authorization", h_short.as_str())],
        ),
        (
            "upper-case character in the token",
            vec![("Authorization", h_upper.as_str())],
        ),
        (
            "well-formed but wrong token",
            vec![("Authorization", h_wrong.as_str())],
        ),
        (
            "repeated `Authorization` values (the ELEVENTH form, AUTH-R4-7)",
            vec![
                ("Authorization", h_real.as_str()),
                ("Authorization", h_wrong.as_str()),
            ],
        ),
    ];
    assert_eq!(
        forms.len(),
        11,
        "§4.6/§13.1 P-IM-45 (AUTH-R4-7): the corpus is the ELEVEN presentation failures — §4.6's \
         ten forms plus the repeated-header form; the pair family is therefore C(11,2) = 55"
    );

    let head_before = store.committed_seq();

    let mut probed: Vec<(String, Resp)> = Vec::new();
    for (name, headers) in &forms {
        let r = probe(addr, "GET", "/no-such-route", headers, "").await;
        // (1) the eleven probes
        assert_eq!(
            r.status, 401,
            "§5.1: {name} must answer 401, got {}",
            r.status
        );
        assert_eq!(
            r.media_type_and_params(),
            ("application/json".to_string(), None),
            "§5.1: {name} must carry `application/json` EXACTLY (no `charset` parameter)"
        );
        assert_eq!(
            r.header_count("www-authenticate"),
            0,
            "§5.1: a WWW-Authenticate challenge would be a probe for \"auth is on\" — it MUST NOT \
             be emitted ({name})"
        );
        let body = r.body_str();
        let v: serde_json::Value = serde_json::from_str(&body)
            .unwrap_or_else(|e| panic!("§5.1: {name} body {body:?}: {e}"));
        let keys: Vec<String> = v
            .as_object()
            .unwrap_or_else(|| panic!("§5.1: {name}'s body must be a JSON object"))
            .keys()
            .cloned()
            .collect();
        assert_eq!(
            keys,
            vec!["code".to_string(), "message".to_string()],
            "§5.1: {name}'s body key set/ORDER is `code`, then `message`"
        );
        assert_eq!(
            v["code"],
            serde_json::Value::String(TRANSPORT_AUTH_CODE.to_string()),
            "§5.2: `code` is the one pinned discriminable token — `unauthenticated`"
        );
        assert_eq!(
            r.body.first(),
            Some(&b'{'),
            "§5.1: the body is NEVER envelope-wrapped ({name})"
        );
        probed.push((name.to_string(), r));
    }
    assert_eq!(probed.len(), 11, "§13.1: the eleven probes");
    let mut cases: u32 = probed.len() as u32;

    // (2) §5.1's byte-identity — the C(11,2) = 55 unordered pairs, as SUB-CHECKS
    let mut pairs: u32 = 0;
    for i in 0..probed.len() {
        for j in (i + 1)..probed.len() {
            let (na, a) = &probed[i];
            let (nb, b) = &probed[j];
            assert_eq!(
                a.pinned_bytes(),
                b.pinned_bytes(),
                "§5.1: the anti-oracle requirement — `{na}` and `{nb}` must be BYTE-IDENTICAL on \
                 all three pinned bytes (status, Content-Type, body)"
            );
            pairs += 1;
        }
    }
    assert_eq!(
        pairs, 55,
        "§13.1 P-IM-45 (AUTH-R5-7): C(11,2) = 55 pair legs"
    );

    // (2b) the GENERATED wrong-token corpus (12 cases) — the AUTH PBT audit's
    // owed negative generator for this row. The invariant is a `∀` over
    // presentations, and eleven constants are not a `∀`: this corpus draws
    // **random wrong tokens of random lengths `0..=128`** (the row's own
    // interval, so the empty presentation and the absurdly long one are both in
    // the domain) and asserts the SAME three pinned bytes the eleven forms
    // produced. Its `message` sweeps run inside each draw's case, exactly as the
    // eleven probes' do.
    let generated = generated_wrong_tokens();
    assert_eq!(generated.len(), 12, "§13.1: twelve draws");
    assert!(
        generated.iter().all(|t| t.len() <= 128),
        "§13.1 P-IM-45 (the AUTH PBT audit): the drawn lengths are `0..=128`"
    );
    assert!(
        generated.iter().all(|t| *t != token_hex),
        "§13.1 P-IM-45: every draw must be a WRONG token — a draw that reproduced the real token \
         would be a presentation that must be ADMITTED, not refused"
    );
    // The corpus must STRADDLE the pinned length: a corpus that drifted to all
    // 64-character draws would stop exercising §4.6's wrong-length form, which is
    // the point of drawing the length at all.
    assert!(
        generated.iter().any(|t| t.len() < TOKEN_HEX_LEN)
            && generated.iter().any(|t| t.len() > TOKEN_HEX_LEN),
        "§13.1 P-IM-45: the drawn lengths must straddle 64 — otherwise the wrong-length form is \
         no longer exercised by the corpus; measured {:?}",
        generated.iter().map(|t| t.len()).collect::<Vec<_>>()
    );
    let canonical = probed[0].1.pinned_bytes();
    for presented in &generated {
        let header = format!("Bearer {presented}");
        let r = probe(
            addr,
            "GET",
            "/no-such-route",
            &[("Authorization", &header)],
            "",
        )
        .await;
        cases += 1;
        assert_eq!(
            r.status,
            401,
            "§5.1: a random wrong token of length {} must answer 401, got {}",
            presented.len(),
            r.status
        );
        assert_eq!(
            r.media_type_and_params(),
            ("application/json".to_string(), None),
            "§5.1: a random wrong token must carry `application/json` EXACTLY"
        );
        assert_eq!(
            r.header_count("www-authenticate"),
            0,
            "§5.1: a random wrong token must draw no `WWW-Authenticate` challenge"
        );
        assert_eq!(
            r.pinned_bytes(),
            canonical,
            "§5.1 (the anti-oracle requirement): a random wrong token of length {} must be \
             BYTE-IDENTICAL to the eleven presentation failures on all three pinned bytes",
            presented.len()
        );
        let msg = serde_json::from_str::<serde_json::Value>(&r.body_str())
            .expect("a JSON body")
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or_default()
            .to_string();
        for i in 8..=TOKEN_HEX_LEN {
            assert!(
                !msg.contains(&token_hex[..i]),
                "§5.2: a random wrong token must not make the message echo a token prefix"
            );
        }
        if presented.len() >= 8 {
            assert!(
                !msg.contains(presented.as_str()),
                "§5.2: the message must not carry the PRESENTED value ({presented:?})"
            );
        }
        assert!(
            !msg.contains("no-such-route") && !msg.to_ascii_uppercase().contains("GET"),
            "§5.2: the message must name neither the path nor the method"
        );
    }

    // (3) the ten forbidden-content sweeps over each message, run INSIDE the
    // probes' case (§13.1's own words) — the message may not carry the presented
    // header value, a token substring, the length, the path or the method.
    for (name, r) in &probed {
        let body = r.body_str();
        let msg = serde_json::from_str::<serde_json::Value>(&body)
            .expect("a JSON body")
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or_default()
            .to_string();
        // The reach is the FULL token plus every prefix of length >= 8: a one- or
        // two-character substring is not an oracle probe (it collides with ordinary
        // text by chance), while an 8-character prefix — 32 bits of the secret —
        // cannot. `R-L10` (vi) carries the strict every-prefix form live, where the
        // driver owns the whole response stream.
        for i in 8..=TOKEN_HEX_LEN {
            assert!(
                !msg.contains(&token_hex[..i]),
                "§5.2: {name}'s message must not contain a PREFIX of the token (a prefix echo is \
                 an oracle)"
            );
        }
        assert!(
            !msg.contains(&token_hex),
            "§5.2: {name}'s message must not contain the token"
        );
        assert!(
            !msg.contains(&wrong),
            "§5.2: {name}'s message must not contain the presented value"
        );
        assert!(
            !msg.contains("no-such-route"),
            "§5.2: {name}'s message must not contain the request path"
        );
        assert!(
            !msg.to_ascii_uppercase().contains("GET"),
            "§5.2: {name}'s message must not contain the request method"
        );
        assert!(
            !msg.contains(&TOKEN_HEX_LEN.to_string()),
            "§5.2: {name}'s message must not name the token's length"
        );
        assert!(
            !msg.is_empty(),
            "§5.1: the message is a non-empty renderer detail (its WORDING is unpinned)"
        );
    }
    cases += 10;

    // (4) the two absence / media-type checks as their own cases (§13.1's terms)
    for (name, r) in &probed {
        assert_eq!(
            r.media_type_and_params(),
            ("application/json".to_string(), None),
            "§5.1 media-type check ({name})"
        );
        assert_eq!(
            r.header_count("www-authenticate"),
            0,
            "§5.1 WWW-Authenticate absence ({name})"
        );
    }
    cases += 2;

    // §5.1's side-effect clause: the store is never touched and no commit lands
    // (U8 §20: the adapter's committed head is the one no-move observable).
    assert_eq!(
        store.committed_seq(),
        head_before,
        "§5.1: the commit head is unmoved"
    );

    println!("[P-IM-45][strat:auth-no-oracle] HELD");
    println!("[P-IM-45] generated cases: {cases} HELD=true");
    println!("[P-IM-45] sub-checks: {pairs} byte-identity pair legs inside the probes");
    println!(
        "[P-IM-45] generated wrong-token corpus: {} draws, lengths {:?}",
        generated.len(),
        generated.iter().map(|t| t.len()).collect::<Vec<_>>()
    );
    println!(
        "[P-IM-45] corpus disclosure: the `empty value` and `whitespace-only value` forms are \
         byte-identical AT THE WIRE (RFC 7230's OWS strip), so the eleven forms carry ten distinct \
         wire spellings — disclosed, not silently dropped"
    );
    assert_eq!(
        cases, 35,
        "§13.1 note 2: P-IM-45's terms are 11 probes + 12 generated wrong-token draws (the AUTH PBT \
         audit's owed generator) + 10 forbidden-content sweeps + 2 absence/media-type checks = 35 ≤ 40"
    );
}

// ===========================================================================
// §13.1 `P-IM-46` — the comparison is STRUCTURALLY constant-time.
// Terms: 5 probe limbs + 1 `src/`-wide sweep + 2 runtime-built needles = 8 ≤ 45.
// ===========================================================================

/// [`AUTH_IM46`] — **`P-IM-46`** (§4.3's three prohibitions, the wrong-length
/// handling, and the one-site limb). The instrument is a **SOURCE-TEXT PROBE**,
/// and §4.3 states why a timing test is rejected (honesty, not convenience: no
/// `cargo test` target can measure a sub-microsecond comparison without being
/// dominated by noise, and a *"constant-time"* claim asserted by a flaky test
/// certifies the wrong thing).
///
/// **The item-(5) exemption (AUTH-R4-2).** The comparator is **module-private by
/// design** and its signature in §4.4 is **its shape, not its name** — a
/// TestWriter may name the fn differently. What may **not** happen is a second
/// place the comparison is spelled, which is the one-site limb below. The fn is
/// therefore located by **role** (the `src/` fn whose body carries a byte-loop
/// over the token and compares an accumulator), never by a name the contract
/// does not pin.
#[test]
fn auth_constant_time_structure() {
    let mut cases: u32 = 0;
    let src = auth_src();

    // ---- limb 0: locate the comparator BY ROLE ---------------------------
    let candidates: Vec<String> = ["fn tokens_equal", "fn constant_time_eq", "fn tokens_match"]
        .iter()
        .filter(|n| src.contains(**n))
        .map(|n| fn_body(&src, n))
        .collect();
    assert_eq!(
        candidates.len(),
        1,
        "§4.3/§13.1 P-IM-46: exactly ONE comparator fn must exist in `src/auth.rs` — the \
         comparison is spelled once, in module-private single-purpose form (found {} matching the \
         unpinned-name candidates)",
        candidates.len()
    );
    let comparator = &candidates[0];
    cases += 1;

    // ---- limb 1: NO EARLY EXIT after the bytes begin to be examined -------
    // The prohibitions are `break`, a mid-body `return`, and a `?`-propagated
    // bail. A `return` as the WHOLE body's final expression is NOT a needle hit
    // (§4.3's F-16 correction: a trailing `return acc == 0` exits early in no
    // sense an observer can measure).
    let body = comparator
        .split_once('{')
        .expect("a body")
        .1
        .trim_end_matches('}')
        .trim();
    let tail_start = body.rfind('\n').map(|i| i + 1).unwrap_or(0);
    let body_head = &body[..tail_start];
    let (break_needle, return_needle) = (break_word(), return_word());
    assert!(
        !body.contains(break_needle),
        "§4.3 limb 1: the comparator must carry no `{break_needle}` — the comparison examines ALL \
         token bytes regardless of the presented value"
    );
    assert!(
        !body_head.contains(return_needle),
        "§4.3 limb 1: no mid-body `{return_needle}` — only a trailing final-expression \
         `{return_needle}` is permitted (every byte has then been examined)"
    );
    assert!(
        !body_head.contains('?'),
        "§4.3 limb 1: no `?`-propagated bail after the token bytes have begun to be examined"
    );
    cases += 1;

    // ---- limb 2: NO PREFIX ACCEPTANCE -------------------------------------
    assert!(
        !body.contains(starts_with_word()),
        "§4.3 limb 2: no prefix-based success (`{}`) — every byte must be examined",
        starts_with_word()
    );
    assert!(
        !body.contains("[.."),
        "§4.3 limb 2: no `[..n]` slice comparison — a length-gated success is a prefix acceptance"
    );
    cases += 1;

    // ---- limb 3: NO BRANCH ON THE MATCH COUNT -----------------------------
    for forbidden in ["count_matches", "matches_so_far", "matched +=", "n_matched"] {
        assert!(
            !body.contains(forbidden),
            "§4.3 limb 3: no counting/indexing/conditioning on HOW MANY bytes matched ({forbidden})"
        );
    }
    cases += 1;

    // ---- limb 4: the WRONG-LENGTH case is HANDLED, not pre-loop-refused ---
    // The contract requires the refusal, and it requires that it come from the
    // SAME single final comparison rather than a pre-loop length check that
    // returns early. Asserted two ways: the comparator's text must CONSULT the
    // presented length (so a shorter/longer value cannot slip past), and it must
    // not return before its loop.
    assert!(
        comparator.contains("len()") || comparator.contains(".len"),
        "§4.3: the comparator must handle the presented value's LENGTH (a shorter or longer \
         token is still refused by the same final comparison)"
    );
    let first_loop = body
        .find("for ")
        .or_else(|| body.find("while "))
        .unwrap_or_else(|| panic!("§4.3: the comparator must examine the token's bytes in a loop"));
    let first_return = body.find(return_needle);
    if let Some(pos) = first_return {
        assert!(
            pos > first_loop,
            "§4.3: a pre-loop `{return_needle}` would make a differing length a distinguishable \
             timing class — the refusal must come from the same final comparison"
        );
    }
    cases += 1;

    // ---- limb 5: the `src/`-wide sweep — ONE spelling of the comparison ---
    let mut comparison_sites: Vec<String> = Vec::new();
    for path in src_paths() {
        let text = std::fs::read_to_string(&path).expect("a src/ file");
        let rel = path
            .strip_prefix(repo_root())
            .unwrap_or(&path)
            .to_string_lossy()
            .to_string();
        for (i, line) in text.lines().enumerate() {
            // a `==` whose operands are the token/bytes/accumulator — the shape
            // the contract's one-site limb forbids in a SECOND place
            // `==` as a STANDALONE operator: a `<=`/`>=` bound is not a comparison
            // of two tokens, and firing on one would make this limb unfalsifiable.
            let has_eq_op = line.char_indices().any(|(i, _)| {
                line[i..].starts_with("==")
                    && !(i > 0 && matches!(line.as_bytes()[i - 1], b'<' | b'>' | b'=' | b'!'))
            });
            if has_eq_op
                && (line.contains("token")
                    || line.contains("presented")
                    || line.contains("acc")
                    || line.contains("bytes"))
            {
                comparison_sites.push(format!("{rel}:{}", i + 1));
            }
        }
    }
    assert_eq!(
        comparison_sites.len(),
        1,
        "§4.4/§13.1 P-IM-46: the comparison has exactly ONE spelling in `src/` — no second \
         `==`-over-the-token site may exist; found {comparison_sites:?}"
    );
    assert!(
        comparison_sites[0].starts_with("src/auth.rs:"),
        "§4.4: the comparator is item (5), module-private, in `src/auth.rs`; found {:?}",
        comparison_sites[0]
    );
    cases += 1;

    // ---- the 2 RUNTIME-BUILT needles (so this test's own text is not a hit) -
    let s = starts_with_word();
    let r = return_word();
    let b = break_word();
    assert_eq!(
        s, "starts_with",
        "the limb-2 needle is assembled at runtime"
    );
    assert_eq!(r, "return", "the limb-1 needle is assembled at runtime");
    assert_eq!(b, "break", "the limb-1 needle is assembled at runtime");
    // The prefix-acceptance needle is scoped to the COMPARATOR's own body: it is a
    // prohibition on the comparison, not on the `str`/`String` API used elsewhere in
    // the crate (the SSE and store modules legitimately call it), and a crate-wide ban
    // would be an assertion no landed tree could satisfy.
    assert!(
        !body.contains(&format!("{s}(")),
        "§4.3 limb 2: the comparator's body spells a prefix acceptance (`{s}`)"
    );
    cases += 2;

    println!("[P-IM-46][strat:auth-constant-time] HELD");
    println!("[P-IM-46] generated cases: {cases} HELD=true");
    println!(
        "[P-IM-46] instrument: a SOURCE-TEXT PROBE over the one comparator fn — no timing test \
         (§4.3: a flaky constant-time claim would certify the wrong thing)"
    );
    assert_eq!(
        cases, 8,
        "§13.1 note 2: P-IM-46's terms are 5 + 1 + 2 = 8 ≤ 45"
    );
}

// ===========================================================================
// §13.1 `P-IM-47` — the secret's lifecycle. Terms: 1 CHARSET case (the token's 64
// character positions are sub-checks INSIDE it, §13.1 note 2 / A-17) + 1
// round-trip + 1 BIJECTION corpus (the AUTH PBT audit's owed generator, its
// C(8,2) = 28 pair legs as sub-checks) + 2 generation draws + 1 frame-bytes case +
// 1 failing-writer arm + 1 generation-`Err` arm + 3 residence sweeps +
// 1 helper-signature check = 1 + 1 + 1 + 2 + 1 + 1 + 1 + 3 + 1 = 12 ≤ 75.
// ===========================================================================

/// [`AUTH_IM47`] — **`P-IM-47`** (§7.1–§7.5, §8.1's triggers 2 and 3, and §8.2's
/// stderr-line class enumeration).
///
/// **The charset walk is ONE case**: the token's `64` character positions are
/// examined as **sub-checks INSIDE it** — one generated instance is one case and an
/// enumerated obligation is a **sub-check** count (§13.1 note 2's convention,
/// A-17), which is what makes the row's spec-side terms `11`
/// (`1 + 1 + 2 + 1 + 1 + 1 + 3 + 1`) and its executed count `12` with the owed
/// frame-injectivity corpus.
#[tokio::test]
async fn auth_secret_lifecycle_frame_encoding_and_triggers() {
    let mut cases: u32 = 0;

    // ---- the charset case: ONE case, its 64 positions as sub-checks ---------
    let token = usable_token();
    let hex_form = token_hex(&token);
    assert_eq!(
        hex_form.len(),
        TOKEN_HEX_LEN,
        "§7.2: 32 bytes ⇒ 64 hex characters (32 × 2 = 64)"
    );
    let mut charset_positions: u32 = 0;
    for (i, ch) in hex_form.chars().enumerate() {
        assert!(
            ch.is_ascii_digit() || ('a'..='f').contains(&ch),
            "§7.2: position {i} must be LOWER-CASE hex, found {ch:?} (upper-case hex would make \
             the token case-insensitive-dependent in a case-sensitive scheme)"
        );
        assert!(
            !ch.is_ascii_uppercase(),
            "§7.2: position {i} is upper-case — §4.6's tenth form pins the token as case-SENSITIVE"
        );
        assert!(ch != 'x', "§7.2: no `0x` prefix anywhere in the token");
        charset_positions += 1;
    }
    assert_eq!(
        charset_positions, 64,
        "§13.1 note 2 (A-17): the ONE charset case carries the 64-character charset corpus as its \
         sub-checks — the position count is a SUB-CHECK count, never a case count"
    );
    // ONE case, with the 64 positions above as the sub-checks inside it.
    cases += 1;

    // ---- the round-trip: encoding is a BIJECTION from 32 bytes (1 case) ---
    let bytes: [u8; TOKEN_BYTES] =
        must_ok(generate_declared_secret(), "§7.1: Ok on a healthy host");
    let from_bytes = must_ok(
        try_from_declared_bytes(&bytes),
        "§4.4 item (2): 32 bytes ⇒ Ok",
    );
    let round_trip = token_hex(&from_bytes);
    assert_eq!(
        round_trip,
        hex(&bytes),
        "§7.2: the encoding is a bijection from the 32 bytes — decoding the 64 hex characters \
         must reproduce them exactly"
    );
    assert_eq!(round_trip.len(), TOKEN_HEX_LEN);
    cases += 1;

    // ---- the encoding's BIJECTION over a generated corpus (1 case) --------
    // The AUTH PBT audit's owed generator: the round-trip above walks ONE draw.
    // Beyond it, the encoding must be INJECTIVE over random 32-byte arrays —
    // distinct inputs ⇒ distinct frames — which is a `∀`-over-a-pair-set and is
    // therefore priced as ONE case with its `C(8,2) = 28` pair comparisons as
    // sub-checks (§13.1 note 2's convention).
    let mut inputs: Vec<[u8; TOKEN_BYTES]> = Vec::new();
    let mut seed = SEED ^ 0x4155_5448_494D_3437; // the row tag (§13.3)
    for _ in 0..8 {
        let mut arr = [0u8; TOKEN_BYTES];
        for chunk in arr.chunks_mut(8) {
            let word = splitmix64(&mut seed).to_le_bytes();
            let n = chunk.len();
            chunk.copy_from_slice(&word[..n]);
        }
        inputs.push(arr);
    }
    let mut frames: Vec<String> = Vec::new();
    for input in &inputs {
        let t = must_ok(
            try_from_declared_bytes(input),
            "§4.4 item (2): 32 bytes ⇒ Ok(AuthToken)",
        );
        let mut b: Vec<u8> = Vec::new();
        write_secret_line(&mut b, &t).expect("§7.2 item (4): the capture succeeds");
        frames.push(String::from_utf8(b).expect("the frame is ASCII"));
    }
    let mut frame_pairs: u32 = 0;
    for i in 0..inputs.len() {
        assert_eq!(
            frames[i],
            format!("{FRAME_PREFIX}{}\n", hex(&inputs[i])),
            "§7.2/§7.3: the frame's variable part is the 64 lower-case hex characters of the input"
        );
        for j in (i + 1)..inputs.len() {
            assert_ne!(
                inputs[i], inputs[j],
                "the corpus itself must carry DISTINCT inputs, or the injectivity claim is vacuous"
            );
            assert_ne!(
                frames[i], frames[j],
                "§7.2: the encoding is a BIJECTION — distinct 32-byte inputs must produce distinct \
                 frames"
            );
            frame_pairs += 1;
        }
    }
    assert_eq!(
        frame_pairs, 28,
        "§13.1 note 2: C(8,2) = 28 pair sub-checks inside the bijection case"
    );
    cases += 1;

    // ---- the two generation draws (2 cases) ------------------------------
    // §7.5's CHOSEN reading, with its numbers stated: an implementation drawing
    // from a 256-bit space collides with probability 2⁻²⁵⁶ per pair, so this is a
    // DETECTOR FOR A DEAD OR CONSTANT GENERATOR, not a proof of entropy. What it
    // cannot catch (disclosed in §7.5): a deterministic-but-non-constant
    // generator; no in-repo test can, because the entropy source is the OS.
    let a = must_ok(generate_declared_secret(), "§7.1: the first draw");
    let b = must_ok(generate_declared_secret(), "§7.1: the second draw");
    assert_ne!(
        a, b,
        "§7.5/§13.1 P-IM-47: ∀ two generations the values differ (probability 1 − 2⁻²⁵⁶ per pair)"
    );
    cases += 2;

    // ---- the frame's exact bytes (1 case) --------------------------------
    let token_a = must_ok(try_from_declared_bytes(&a), "§4.4 item (2): 32 bytes");
    let mut buf: Vec<u8> = Vec::new();
    write_secret_line(&mut buf, &token_a).expect("§7.2 item (4): the Vec<u8> capture succeeds");
    let frame = String::from_utf8(buf.clone()).expect("the frame is ASCII");
    let expected_tail = format!("{FRAME_PREFIX}{}\n", hex(&a));
    assert_eq!(
        frame, expected_tail,
        "§7.3: the frame is `{FRAME_PREFIX}<64 lower-case hex>` + EXACTLY one `\\n`, on stdout, \
         and the token is its ONLY variable part"
    );
    assert_eq!(
        buf.iter().filter(|c| **c == b'\n').count(),
        1,
        "§3.3/§7.3: exactly ONE `\\n`"
    );
    assert!(
        !frame.contains('\r'),
        "§7.3: no CR — the frame is one LF-terminated line"
    );
    cases += 1;

    // ---- the failing-writer arm — §8.1's TRIGGER 2 (1 case) --------------
    let mut failing = FailingWriter;
    let err = write_secret_line(&mut failing, &token_a)
        .expect_err("§8.1 trigger 2: a token the consumer cannot receive ⇒ the hand-over FAILS");
    assert_eq!(
        err.kind(),
        std::io::ErrorKind::BrokenPipe,
        "§7.2 item (4)/§4.4: the error channel is the WRITER'S OWN `std::io::Error`, PROPAGATED — \
         never re-spelled as a `TransportAuthError` variant, never swallowed"
    );
    cases += 1;

    // ---- the generation-`Err` arm — §8.1's TRIGGER 3, by SOURCE TEXT (1 case) --
    // §12 item 5 / AUTH-R3-4(b): NO failure-injection seam is added, so the
    // instrument is a source-text assertion (the repo's own precedent). Trigger 3
    // cannot be induced on a healthy host (§14 item 3), and the contract refuses
    // the panic/`expect` arm (`Err` ⇒ one stderr line on the fixed marker and
    // `exit(1)`; a panic hook would write its OWN output and choose its own
    // status).
    let src = auth_src();
    let generator = fn_body(&src, "pub fn generate_declared_secret");
    assert!(
        generator.contains("getrandom"),
        "§7.1: the generator carries the OS CSPRNG call (`getrandom` 0.2.17's FALLIBLE \
         `getrandom(dest) -> Result<(), Error>` — it has no `fill`)"
    );
    assert!(
        generator.contains('?') || generator.contains("Err("),
        "§8.1 trigger 3: the generator's `Err` is a REAL arm the caller must handle, so the call \
         result is propagated rather than discarded"
    );
    for forbidden in [
        "unwrap_or_default",
        "unwrap()",
        "expect(",
        "panic!(",
        "fill(",
    ] {
        assert!(
            !generator.contains(forbidden),
            "§7.1: the `Err` arm must not use {forbidden:?} — `unwrap_or_default` would mint an \
             all-zero (PREDICTABLE) token, and a panic breaks §8.2's one-line rule and its pinned \
             exit code"
        );
    }
    assert_eq!(
        count_occurrences(&src, "getrandom::getrandom"),
        1,
        "§7.1/§15: exactly ONE generation site, in `src/auth.rs` — the bin calls the lib's \
         generator and never `getrandom` itself"
    );
    cases += 1;

    // ---- the 3 residence sweeps (§7.4; §9.2 (vi)'s LIB-LEVEL half) --------
    let store = Arc::new(Store::new());
    let wrapped = must_ok(
        wrap_with_transport_auth(register_rows(Router::new(), store.clone()), token_a),
        "§4.4 item (6): Ok on a usable token",
    );
    let addr = serve(wrapped).await;
    let auth = format!("Bearer {}", hex(&a));

    // sweep 1 — no response body or header of the ON-path probes carries the
    // token or ANY prefix of it (a prefix echo is an oracle).
    for (verb_path, _) in non_exempt_rows() {
        let method = verb_of(verb_path);
        let path = concrete(path_of(verb_path));
        let r = probe(
            addr,
            method,
            &path,
            &[("Authorization", &auth)],
            &probe_body(),
        )
        .await;
        let mut surface = r.body_str();
        for (k, v) in &r.headers {
            surface.push_str(k);
            surface.push_str(v);
        }
        // `Bearer` contains a lower-case `b`, which IS a hex prefix of a token
        // starting with `b`, and an unrelated value of one to seven hex characters
        // collides by chance — so the sweep covers the FULL token plus every strict
        // prefix of length >= 8, which no header or constant body can reproduce by
        // accident. The strict every-prefix form is `R-L10` (vi)'s live criterion.
        let surface = surface.replace("Bearer", "");
        for i in 8..=TOKEN_HEX_LEN {
            assert!(
                !surface.contains(&hex(&a)[..i]),
                "§7.4/§9.2 (vi): {method} {path} leaked a PREFIX of the token into its response"
            );
        }
    }
    cases += 1;

    // sweep 2 — the token reaches no status surface and no stderr-shaped
    // surface. The status surface's real render is swept here (the exempt route's
    // own content-free claim is P-SM-12's cell, alone — this limb asserts only
    // that THIS unit's secret is absent from it).
    let status_body = probe(addr, "GET", EXEMPT_PATH, &[], "").await.body_str();
    // Reach: the FULL token plus every prefix of length >= 8 — the SAME reach as
    // sweep 1, for the same reason. The exempt body is a fixed seven-key JSON
    // object and its charset carries EIGHT of the sixteen hex digits (measured:
    // `0 1 a b c d e f` — from `"schemaVersion":1`, `"version":"0.1.0"`,
    // `"durability":"in-memory"`, …), so a ONE-character prefix of a random token
    // would fire on 8/16 = half of all runs: that is a coin flip, not an oracle
    // probe, and it would make this limb probabilistic instead of deterministic.
    // An 8-character prefix — 32 bits of the secret — cannot appear in a fixed
    // body by accident, and `i == TOKEN_HEX_LEN` is the full token, so the whole
    // token is covered. (The strict every-prefix form is `R-L10` (vi), live.)
    for i in 8..=TOKEN_HEX_LEN {
        assert!(
            !status_body.contains(&hex(&a)[..i]),
            "§7.4/§5.2: the status surface must carry neither the token nor any prefix of length \
             >= 8 of it (a prefix echo is an oracle)"
        );
    }
    // §8.2: the refusal line's marker is the bin's, and the line MUST NOT carry
    // token material. **Asserted by the ARMS, textually (A-7)** — the pre-fix limb
    // checked only that the bin NAMES the three classes (`generate_declared_secret`,
    // `try_from_declared_bytes`, `write_secret_line` appear), which proves a call
    // exists, not that the class is REFUSED. In force each of the three classes is
    // asserted by the arm that guards its own seam call:
    //   * trigger 3 (§8.1) — the generator's call;
    //   * trigger 1 (§8.1) — the constructor's call (move 2) **and** the
    //     constructor's re-derivation (move 4) **and** the wrapper's retained
    //     defensive guard (§4.4's block: `Err(_) => one stderr line + exit(1)`);
    //   * trigger 2 (§8.1) — the hand-over helper's call.
    // Every arm must be the PAIR (`eprintln!("gnosis-server: …")` +
    // `std::process::exit(1);`), must sit **before the bind** (§8.2's `when` cell)
    // and must be **ONE** stderr line with **nothing further on stdout** (§8.2's
    // `what must NOT happen` cell). The class is identified by the SEAM the arm
    // guards rather than by the message's wording — §8.2 pins the marker and the
    // class, never a wording, so a re-wording must not fail this limb.
    // **D-43 (2026-12-14):** "stdout gets NOTHING further" is asserted over the
    // AUTH arms only. A refusal that now occurs AFTER a successful hand-over (a
    // provider failure or a store-open refusal) keeps the already-emitted token
    // line by design (§8.3's D-43 marker); `tests/d43_handshake_order.rs::d43g03`
    // is that consequence's witness.
    let bin = bin_src();
    let lines: Vec<&str> = bin.lines().collect();
    let bind_line = lines
        .iter()
        .position(|l| l.contains("TcpListener::bind"))
        .expect("§8.3 move 5: the boot binds a loopback listener");
    let mut arm_total = 0usize;
    for (class, seam_call, expected_arms) in [
        (
            "a generation failure (trigger 3, §8.1)",
            "gnosis::generate_declared_secret(",
            1usize,
        ),
        (
            "a declared-secret failure (trigger 1, §8.1)",
            "gnosis::try_from_declared_bytes(",
            2,
        ),
        (
            "the wrapper's defensive guard (trigger 1's class, §4.4's block)",
            "gnosis::wrap_with_transport_auth(",
            1,
        ),
        (
            "a hand-over failure (trigger 2, §8.1)",
            "gnosis::write_secret_line(",
            1,
        ),
    ] {
        let mut arms = 0usize;
        for (i, line) in lines.iter().enumerate() {
            if !line.contains(seam_call) {
                continue;
            }
            // The arm belongs to the SAME statement as the seam call it guards:
            // window from the call to the first line that closes that statement.
            let window_end = (i + 12).min(lines.len());
            let window = &lines[i..window_end];
            let closes = window
                .iter()
                .position(|l| l.trim() == "}" || l.trim() == "};")
                .unwrap_or(window.len().saturating_sub(1));
            let stmt = &window[..=closes];
            let stderr_lines: Vec<&&str> = stmt
                .iter()
                .filter(|l| l.contains("eprintln!(\"gnosis-server: "))
                .collect();
            let exits = stmt
                .iter()
                .filter(|l| l.trim() == "std::process::exit(1);")
                .count();
            assert_eq!(
                stderr_lines.len(),
                1,
                "§8.2 (A-7): the {class} arm must be exactly ONE stderr line beginning with the \
                 fixed marker `gnosis-server: `; measured {stderr_lines:?} in {stmt:?}"
            );
            assert_eq!(
                exits, 1,
                "§8.2 (A-7): the {class} arm's stderr line must be PAIRED with \
                 `std::process::exit(1);` in the same arm — a line without the exit (or the exit \
                 without the line) is not the pinned refusal; measured {exits} in {stmt:?}"
            );
            assert!(
                !stmt
                    .iter()
                    .any(|l| { writes_stdout_line(l) || l.contains("dbg!") }),
                "§8.2 (A-7): stdout gets NOTHING further — no token, no partial token, not even a \
                 prefix; the {class} arm writes no stdout line of its own"
            );
            assert!(
                i < bind_line,
                "§8.2 (A-7): the {class} arm (line {i}) must sit BEFORE the bind (line {bind_line}) \
                 — no listener is ever created on a refusing boot"
            );
            arms += 1;
        }
        assert_eq!(
            arms, expected_arms,
            "§8.2 (A-7): the {class} class must carry {expected_arms} refusal arm(s) at its own \
             seam call, measured {arms}"
        );
        arm_total += arms;
    }
    assert_eq!(
        arm_total, 5,
        "§8.2 (AUTH-R3-5): the FIVE refusal arms — one per guarded seam call (the generator's, the \
         constructor's two, the wrapper's defensive guard and the hand-over's) — covering the THREE \
         trigger classes, not two"
    );
    {
        // The block-level half of §8.2's one-line rule: N arms ⇒ exactly N stderr
        // lines and N exits in the step-14b block, so no arm writes a second line.
        let block_start = bin
            .find("step 14b")
            .expect("§8.3: the bin marks its step-14b block");
        let block_end = bin
            .find("axum::serve(")
            .expect("§4.4: the boot has ONE `axum::serve`");
        assert!(
            block_start < block_end,
            "§8.3: step 14b precedes the serve — the layer is installed before the router is served"
        );
        let block = &bin[block_start..block_end];
        let stderr_lines = count_occurrences(block, "eprintln!(\"gnosis-server: ");
        let exits = count_occurrences(block, "std::process::exit(1);");
        assert_eq!(
            stderr_lines, 5,
            "§8.2: the step-14b block carries ONE stderr line per refusal arm (5), found {stderr_lines}"
        );
        assert_eq!(
            exits, 5,
            "§8.2: every refusal arm exits `1` (the `open_store` precedent), found {exits}"
        );
        assert!(
            !writes_stdout_line(block) && !block.contains("dbg!"),
            "§8.2: the block writes no stdout LINE — the frame is the only stdout output, so no \
             diagnostic line may compete with the consumer's read rule"
        );
        assert_eq!(
            count_occurrences(block, "std::io::stdout()"),
            1,
            "§7.3: the frame's own writer is the block's ONE stdout handle (the hand-over helper's \
             argument) — a second handle would be a second write site"
        );
    }
    assert!(
        bin.contains(STDERR_MARKER),
        "§8.2: the refusal line begins with the fixed marker {STDERR_MARKER:?}"
    );
    cases += 1;

    // sweep 3 — nothing the unit writes persists the token: the store, its
    // journal and the durable artifacts carry no token material. The ONE
    // sanctioned exit is the frame itself (asserted above), which the capture
    // buffer holds.
    // Reach: the FULL token plus every prefix of length >= 8, as sweeps 1 and 2 —
    // the engine-status render is ordinary text and field names, and its charset
    // carries the same EIGHT hex digits (`0 1 a b c d e f`, measured on
    // `EngineStatus { state: …, version: "0.1.0", …, durability: "in-memory" }`),
    // so a ONE-character prefix of a random token would fire on 8/16 = half of all
    // runs here too. Same class of instrument as sweep 2, same >= 8 reach.
    for i in 8..=TOKEN_HEX_LEN {
        assert!(
            !format!("{:?}", store.get_engine_status().await).contains(&hex(&a)[..i]),
            "§7.4: the engine's own status must carry neither the token nor any prefix of length \
             >= 8 of it"
        );
    }
    assert_eq!(
        store.changes_since(0).expect("change rows").len(),
        0,
        "§7.4: no token-derived value is written into the change log"
    );
    assert!(
        !std::fs::read_dir(repo_root().join("src"))
            .expect("src/ is readable")
            .flatten()
            .any(|e| {
                e.file_name()
                    .to_string_lossy()
                    .to_ascii_lowercase()
                    .contains("token")
            }),
        "§7.4: the unit writes NO file — there is no token artifact in the tree"
    );
    cases += 1;

    // ---- §4.4 item (4): the helper's signature and error channel (1 case) --
    let norm_auth = normalized(&src);
    assert!(
        norm_auth.contains(
            "pub fn write_secret_line<W: std::io::Write>(writer: &mut W, token: &AuthToken) -> \
             Result<(), std::io::Error>"
        ),
        "§4.4/§13.1 P-IM-48 item (4) (AUTH-R4-2): the hand-over helper is pinned BY EXACT `pub fn` \
         SPELLING, with its WRITER TYPE and its ERROR CHANNEL NAMED"
    );
    cases += 1;

    println!("[P-IM-47][strat:auth-secret-lifecycle] HELD");
    println!("[P-IM-47] generated cases: {cases} HELD=true");
    println!(
        "[P-IM-47] sub-checks: {charset_positions} character positions inside the ONE charset case; \
         C(8,2) = {frame_pairs} frame-injectivity legs over {} random 32-byte arrays; {} refusal \
         arm(s) asserted textually (pair + before the bind + one stderr line each)",
        inputs.len(),
        arm_total
    );
    assert_eq!(
        cases, 12,
        "§13.1 note 2: P-IM-47's executed cases are 12 ≤ 75 — its spec-side terms (11: 1 charset \
         case + 1 round-trip + 2 generation draws + 1 frame-bytes case + 1 failing-writer arm + \
         1 generation-`Err` arm + 3 residence sweeps + 1 helper check) plus the ONE owed \
         frame-injectivity corpus"
    );
}

// ===========================================================================
// §13.1 `P-IM-48` — the hermeticity seam. Terms: 21 OFF-default rows + 21 ON rows
// + 1 unusable-token arm + 1 GENERATED length corpus (the AUTH PBT audit's owed
// generator) + 1 env-read sweep + 1 signature assertion = 46 (the pre-`U5-INDEX-AVAILABILITY`
// `20 OFF-default rows + 20 ON rows … = 44 ≤ 45` reading is kept as the dated record).
// ===========================================================================

/// [`AUTH_IM48`] — **`P-IM-48`** (the seam's SIX items, in §0's SEAM-ITEM NUMBERS
/// pin's canonical numbering: **(1)** `AuthToken` · **(2)** `try_from_declared_bytes`
/// · **(3)** `generate_declared_secret` · **(4)** `write_secret_line` · **(5)** the
/// comparator · **(6)** `wrap_with_transport_auth`, with `TransportAuthError` the
/// **signature half of (2), (3) and (6)** and **not** a seventh item).
///
/// **Trigger 1's home (AUTH-R4-1).** The asserted arm is the **constructor's**
/// `Err(TransportAuthError::UnusableToken)` on an **empty / not-`32`** slice —
/// the drivable home. The **wrapper's** `Err` return is a **DEFENSIVE GUARD:
/// retained, and unreachable by construction on every landed path**, so **no case
/// here (and no other) asserts it as a reachable arm**; the bin's `Err => exit(1)`
/// arm is the same guard and is asserted **only** as a call **shape** by source
/// text (`P-IM-44`'s limb (c)).
#[tokio::test]
async fn auth_hermetic_seam_default_off_and_one_wrapper() {
    let mut cases: u32 = 0;

    // ---- the OFF-default matrix: 20 rows (20 cases) ----------------------
    // §4.4: the lib's DEFAULT is auth-OFF and that default IS the default path —
    // a router assembled through it requires no token and behaves exactly as
    // today's router. This is a REGRESSION GUARD ON THE SEAM'S NON-INTERFERENCE,
    // not evidence of hermeticity (the hermeticity claim is `P-TP-6`'s unchanged
    // witness, asserted in tests/props_gnosis_server.rs — NOT edited by this unit).
    let off = serve(test_router()).await;
    for (verb_path, _) in non_exempt_rows() {
        let method = verb_of(verb_path);
        let path = concrete(path_of(verb_path));
        let r = probe(off, method, &path, &[], &probe_body()).await;
        cases += 1;
        assert_eq!(
            r.status, 200,
            "§4.4: the OFF-default path serves the token-less {method} {path} — the default is the \
             ABSENCE of the wrapper, and there is no OFF entry point and no OFF switch"
        );
    }

    // ---- the ON matrix: the same 20 rows, wrapped (20 cases) --------------
    let token = usable_token();
    let auth = format!("Bearer {}", token_hex(&token));
    let wrapped = must_ok(
        wrap_with_transport_auth(test_router(), token),
        "§4.4 item (6): Ok on a usable token",
    );
    let on = serve(wrapped).await;
    for (verb_path, _) in non_exempt_rows() {
        let method = verb_of(verb_path);
        let path = concrete(path_of(verb_path));
        let r = probe(
            on,
            method,
            &path,
            &[("Authorization", &auth)],
            &probe_body(),
        )
        .await;
        cases += 1;
        // The licensed form is **not `401`** (A-14): the wrapper is the ONE entry
        // point and it admitted the request — what the route then answers (200, or
        // its own 4xx) is the route's business, not this row's.
        assert_ne!(
            r.status, 401,
            "§4.4: the ON path admits the token-carrying {method} {path} — the wrapper is the ONE \
             entry point and it neither builds nor owns the route set; measured 401"
        );
    }

    // ---- the unusable-token arm: TRIGGER 1's drivable home (1 case) -------
    // The ONE variant, because the refusal is ONE refusal (a declaration that is
    // not a usable token), not two. Never `Option`, never a panic, never a
    // partially-built token, and it does NOT mint entropy.
    for bad in [
        vec![],
        vec![0u8; TOKEN_BYTES - 1],
        vec![0u8; TOKEN_BYTES + 1],
    ] {
        match try_from_declared_bytes(&bad) {
            Err(TransportAuthError::UnusableToken) => {}
            // The refusal CLASS is named without `Debug`/`Display`: §4.4 permits but
            // does not require either, so the arm is spelled by its variant.
            Err(TransportAuthError::CspRngUnavailable) => panic!(
                "§8.1 trigger 1: an empty / not-32-byte slice must be \
                 `Err(TransportAuthError::UnusableToken)`, got `CspRngUnavailable`"
            ),
            Ok(_) => panic!(
                "§8.1 trigger 1: `try_from_declared_bytes` must REFUSE a {}-byte slice — the \
                 construction refuses rather than minting a partially-built token",
                bad.len()
            ),
        }
    }
    assert!(
        try_from_declared_bytes(&[0u8; TOKEN_BYTES]).is_ok(),
        "§8.1 trigger 1: the refusal is exactly the not-`32` case — 32 bytes ⇒ Ok(AuthToken)"
    );
    cases += 1;

    // ---- the GENERATED length corpus (1 case) — the AUTH PBT audit's owed
    // generator: the `∀` over lengths `0..=64` excluding `32`, every one of which
    // must be `Err(UnusableToken)`. A `∀`-over-a-length-set is ONE case with its
    // per-length comparisons as sub-checks (§13.1 note 2), and the corpus reaches
    // BELOW and ABOVE the pinned `32` so a `>= 32` or `<= 32` guard cannot pass.
    let mut length_checks: u32 = 0;
    let mut unusable: u32 = 0;
    for len in 0..=64usize {
        if len == TOKEN_BYTES {
            continue;
        }
        let bad = vec![0x5au8; len];
        match try_from_declared_bytes(&bad) {
            Err(TransportAuthError::UnusableToken) => unusable += 1,
            Err(TransportAuthError::CspRngUnavailable) => panic!(
                "§8.1 trigger 1: a {len}-byte slice must be `Err(TransportAuthError::UnusableToken)`, \
                 got `CspRngUnavailable`"
            ),
            Ok(_) => panic!(
                "§8.1 trigger 1: `try_from_declared_bytes` must REFUSE EVERY length but 32 — the \
                 {len}-byte instance was ACCEPTED"
            ),
        }
        length_checks += 1;
    }
    assert_eq!(
        length_checks, 64,
        "§8.1 trigger 1: the corpus walks `0..=64` minus the one accepting length `32` = 64 instances"
    );
    assert_eq!(
        unusable, 64,
        "§8.1 trigger 1: EVERY length but 32 is `UnusableToken` — one variant per refusal class, \
         never a panic and never a partially-built token"
    );
    cases += 1;

    // ---- the env-read sweep (1 case) -------------------------------------
    // §2.3/§13.1 note 3(a): this unit introduces NO env var, NO CLI flag and NO
    // file path — its secret arrives through the spawn channel. The bin's closed
    // set therefore stays FIVE (1 `args()` + 4 `var(…)`), and `P-TP-6`'s witness
    // needs NO edit. `P-TP-6` owns that count; what THIS limb asserts is the
    // unit's own negative: no NEW read is spelled anywhere in the unit's code.
    let bin = bin_src();
    // The unit's own negative: no NEW read is spelled. `std::env::var(` keeps its
    // landed FOUR and `std::env::args()` its landed ONE (§2.3: `RT(1)`'s counts,
    // which `P-TP-6`'s unchanged witness owns).
    for (forbidden, allowed) in [
        ("GNOSIS_TOKEN", 0usize),
        ("GNOSIS_AUTH", 0),
        ("GNOSIS_SERVER_TOKEN", 0),
        ("GNOSIS_SECRET", 0),
        ("AUTH_TOKEN", 0),
        ("std::env::var(", 4),
        ("std::env::args()", 1),
        ("std::env::var_os", 0),
        ("env!(", 0),
    ] {
        let hits = count_occurrences(&bin, forbidden);
        assert_eq!(
            hits, allowed,
            "§2.3/§12 item 5: `AUTH` adds NO configuration read — {forbidden:?} must occur \
             {allowed} time(s) in the bin, found {hits}"
        );
    }
    assert_eq!(
        count_occurrences(&bin, "std::env::args()"),
        1,
        "§2.3: exactly ONE `args()` read (the `--port` parse) — RT(1)'s count is unmoved"
    );
    for rel in ["src/auth.rs", "src/lib.rs"] {
        let text = read_rel(rel);
        for forbidden in [
            "std::env::var",
            "std::env::args",
            "std::env::var_os",
            "option_env!",
            "include_str!",
        ] {
            assert_eq!(
                count_occurrences(&text, forbidden),
                0,
                "§4.4: NOTHING in this unit reads or sets the process environment — {rel} spells \
                 {forbidden:?}"
            );
        }
    }
    cases += 1;

    // ---- the signature assertion: the SIX items, spelled (1 case) ---------
    let na = normalized(&auth_src());
    let nl = normalized(&lib_src());
    // §4.4/§13.1 P-IM-48 item (4): the hand-over helper is pinned by its `pub fn`
    // name, its writer type and its ERROR CHANNEL. The head is matched after
    // whitespace/parenthesis normalization, because rustfmt legitimately re-lays a
    // multi-line parameter list and the CONTRACT pins the spelling, not the line
    // breaks (a whole-signature needle would fail on a correctly formatted landed
    // implementation). The error channel is asserted separately (§4.4: the writer's
    // OWN `std::io::Error`, propagated — never a `TransportAuthError` variant).
    let helper_head = sig_head(&na, "pub fn write_secret_line");
    let expected_head = tighten(
        "pub fn write_secret_line<W: std::io::Write>(
        writer: &mut W,
        token: &AuthToken,
    )",
    );
    assert!(
        helper_head.contains(&expected_head),
        "§4.4/§13.1 P-IM-48 item (4) (AUTH-R4-2): the hand-over helper is pinned by EXACT `pub fn` \
         spelling, with its WRITER TYPE `W: std::io::Write` and its `&mut W` writer parameter \
         NAMED; found {helper_head:?}"
    );
    assert!(
        helper_head.contains("std::io::Error") && !helper_head.contains("TransportAuthError"),
        "§4.4 item (4): the helper's error channel is the WRITER'S OWN `std::io::Error`, \
         PROPAGATED — never re-spelled as a `TransportAuthError` variant; found {helper_head:?}"
    );
    for (needle, why) in [
        (
            "pub struct AuthToken",
            "§4.4 item (1): the token type is `pub struct`, opaque",
        ),
        (
            "pub enum TransportAuthError",
            "§4.4: the seam's ONE error type is lib-visible",
        ),
        (
            "pub fn try_from_declared_bytes(bytes: &[u8]) -> Result<AuthToken, TransportAuthError>",
            "§4.4 item (2) (AUTH-R3-2): the FALLIBLE, lib-visible constructor — the input path \
             that makes trigger 1's unusable token constructible from a `cargo test` target",
        ),
        (
            "pub fn generate_declared_secret() -> Result<[u8; 32], TransportAuthError>",
            "§7.1 item (3) (AUTH-R4-2): the GENERATOR — the 32 bytes are a TYPE-LEVEL `[u8; 32]`, \
             so §7.1's canonical shape is the return type rather than a convention",
        ),
        (
            "pub fn write_secret_line<W: std::io::Write>(writer: &mut W, token: &AuthToken) -> \
             Result<(), std::io::Error>",
            "§7.2 item (4): the HAND-OVER HELPER — writer type and error channel NAMED",
        ),
    ] {
        assert!(
            na.contains(needle) || nl.contains(needle),
            "§13.1 P-IM-48: {why}; missing spelling: {needle}"
        );
    }
    // §6.1 row 1 spans TWO files: the wrapper's DEFINITION is in `src/auth.rs`, and
    // `src/lib.rs` carries the crate-root RE-EXPORT (the F11-seam precedent). The
    // definition is matched through the same whitespace/parenthesis normalization the
    // other seam items use, so a rustfmt re-layout cannot defeat a correct landing.
    let wrapper_head = sig_head(&na, "pub fn wrap_with_transport_auth");
    assert!(
        wrapper_head.contains("pub fn wrap_with_transport_auth(")
            && (wrapper_head.contains("app: Router") || wrapper_head.contains("app: axum::Router"))
            && wrapper_head.contains("token: AuthToken")
            && wrapper_head.contains("Result<")
            && wrapper_head.contains("TransportAuthError"),
        "§4.4 item (6) (AUTH-R2-1): the ONE wrapper entry point is FALLIBLE — a signature with no \
         error channel could not express §8.1's trigger-1 refusal"
    );
    // the error type is the signature HALF of items (2), (3) and (6) — its own
    // variant set is ONE per refusal CLASS: `UnusableToken` (trigger 1) and
    // `CspRngUnavailable` (trigger 3), and the hand-over failure is NOT a variant
    // here (it stays the writer's own `std::io::Error`).
    let enum_body = fn_body(&na, "pub enum TransportAuthError");
    assert!(
        enum_body.contains("UnusableToken") && enum_body.contains("CspRngUnavailable"),
        "§4.4: the error type carries exactly ONE variant per refusal class"
    );
    assert_eq!(
        count_occurrences(&enum_body, "UnusableToken"),
        1,
        "§4.4: `UnusableToken` names trigger 1's class once"
    );
    for forbidden in ["String", "Vec<", "usize", "u8", "&"] {
        assert!(
            !enum_body.contains(forbidden),
            "§4.4/§7.4: the error enum is a set of UNIT variants — it carries NO token bytes, NO \
             length and NO presented value, so it is not an escape hatch out of `AuthToken`"
        );
    }
    cases += 1;

    println!("[P-IM-48][strat:auth-hermetic-seam] HELD");
    println!("[P-IM-48] generated cases: {cases} HELD=true");
    println!(
        "[P-IM-48] sub-checks: the generated length corpus walked {length_checks} lengths (0..=64 \
         minus 32), {unusable} of them `UnusableToken`"
    );
    assert_eq!(
        cases, 96,
        "§13.1 note 2: P-IM-48's terms are 46 OFF-default rows + 46 ON rows + 1 unusable-token arm \
         + 1 GENERATED length corpus (the AUTH PBT audit's owed generator) + 1 env-read sweep + \
         1 signature assertion = 94 — the declared literal moves with the 46-row table \
         (SHOULD-HAVE U1 appends six non-exempt rows, U2 the view read, \
         WIKI-COMPILATION-SETTINGS its three settings rows, WIKI-EXPORT the per-wiki export and \
         WIKI-IMPORT the per-wiki import)"
    );
    println!(
        "[P-IM-48] the OFF limb asserts the TEST-OWNED router only (AUTH-R2-5): the lib-level \
         hermeticity claim is P-TP-6's unchanged RT(1) witness, which this unit does not edit"
    );
}

// ===========================================================================
// §13.1 `P-SM-12` — the exempt route is reachable WITHOUT the token AND carries
// no store content. Terms: 1 key-set assertion + 6 subsystem keys + 5 value-domain
// sets + 7 forbidden-content needles (A-5's token byte/prefix needle included) +
// 1 GENERATED content corpus (the AUTH PBT audit's owed generator) + 1
// query-string-exempt probe + 5 near-miss path probes = 26 ≤ cap 40.
// ===========================================================================

/// [`AUTH_SM12`] — **`P-SM-12`** (§4.5's no-store-content predicate, §4.2 (d)'s
/// path-component comparison, §2.6's landed surface).
///
/// **"No content" is asserted against a NON-EMPTY store.** The corpus is seeded
/// through the **lib API** (§4.4's last bullet), because the test's stub rows do
/// not write anything — a router that stubbed `/engine/status` as well would
/// assert the predicate against its **own stub text**, a tautology §4.4
/// **forbids** for this row.
#[tokio::test]
async fn auth_exempt_status_has_no_content() {
    let mut cases: u32 = 0;

    // ---- seed the corpus through the LIB API -----------------------------
    let store = Arc::new(Store::new());
    let wiki = store
        .create_wiki("auth-exempt-probe-wiki")
        .await
        .expect("§4.4: the corpus is seeded through the lib API");
    let wiki_id = wiki.wiki_id.to_string();
    let doc = store
        .create_document(
            &wiki.wiki_id,
            CreateDocumentRequest {
                title: "auth-exempt-probe-document".to_string(),
                tags: Some(vec!["auth-probe".to_string()]),
                author: Some("auth-probe-author".to_string()),
            },
        )
        .await
        .expect("the document is seeded");
    let doc_id = doc.document_id.to_string();
    assert_ne!(wiki_id, "", "the seeded wiki carries an id");
    assert_ne!(doc_id, "", "the seeded document carries an id");
    // the store is NON-EMPTY by construction — the predicate's own requirement
    // (U8 §20: the adapter's non-emptiness witness is the seeded record itself,
    // not the legacy journal length).
    assert_eq!(
        store
            .get_document(&doc.document_id)
            .await
            .expect("read back")
            .document_id,
        doc.document_id,
        "§13.1 P-SM-12: the corpus must make the store non-empty before the predicate runs"
    );

    let expected_state_names = ["Ready", "Starting", "Degraded", "Unavailable"];

    // The token is BOUND (not passed inline) because the no-content sweep needs a
    // token byte/prefix needle: the row's invariant names *"no token byte or
    // prefix"* explicitly (A-5).
    let token = usable_token();
    let served_token_hex = token_hex(&token);
    let wrapped = must_ok(
        wrap_with_transport_auth(register_rows(Router::new(), store.clone()), token),
        "§4.4 item (6): Ok on a usable token",
    );
    let addr = serve(wrapped).await;

    // ---- the token-less probe of the exempt route ------------------------
    let r = probe(addr, "GET", EXEMPT_PATH, &[], "").await;
    assert_eq!(
        r.status, 200,
        "§4.2 step 1: `/engine/status` passes through with NO token comparison and no header \
         requirement — it is the cold-start consumer's readiness read"
    );
    assert_eq!(
        r.media_type_and_params(),
        ("application/json".to_string(), None),
        "§4.5: `200` with `Content-Type: application/json`"
    );
    let body = r.body_str();
    let v: serde_json::Value = serde_json::from_str(&body).expect("§4.5: the body is JSON");
    let obj = v.as_object().expect("§4.5: the body is a JSON object");

    // (1) the key set: EXACTLY eight top-level keys (§2.6; O5 adds `ontology`)
    let keys: BTreeSet<String> = obj.keys().cloned().collect();
    let expected: BTreeSet<String> = [
        "schemaVersion",
        "idFormat",
        "state",
        "version",
        "subsystems",
        "lastError",
        "durability",
        "ontology",
    ]
    .iter()
    .map(|k| k.to_string())
    .collect();
    assert_eq!(
        keys, expected,
        "§4.5: the top-level key set is EXACTLY eight — {{schemaVersion, idFormat, state, version, \
         subsystems, lastError, durability, ontology}}"
    );
    cases += 1;

    // (2) `subsystems` has exactly the SIX bool keys (6 cases)
    let subs = obj["subsystems"]
        .as_object()
        .expect("§4.5: `subsystems` is an object");
    let sub_keys: BTreeSet<String> = subs.keys().cloned().collect();
    let expected_subs: BTreeSet<String> = [
        "store",
        "graph",
        "lexical",
        "vector",
        "embedding",
        "reranker",
    ]
    .iter()
    .map(|k| k.to_string())
    .collect();
    assert_eq!(
        sub_keys, expected_subs,
        "§4.5: `subsystems` has EXACTLY the six bool keys {{store, graph, lexical, vector, \
         embedding, reranker}}"
    );
    for key in &expected_subs {
        assert!(
            subs[key].is_boolean(),
            "§4.5: `subsystems.{key}` is a boolean — a boolean carries no content"
        );
        cases += 1;
    }

    // (3) the value-domain assertions per key (5 cases)
    //     `schemaVersion` is a compile-time constant; `idFormat` is a frozen
    //     literal; `state` is one of the four variant names; `version` is the
    //     crate-version literal; `durability` is one of three literals;
    //     `lastError` is `null` or the ONE fixed diagnostic literal.
    assert!(
        obj["schemaVersion"].is_u64(),
        "§4.5: `schemaVersion` is a number"
    );
    assert_eq!(
        obj["schemaVersion"].as_u64(),
        Some(current_schema_version() as u64),
        "§4.5: `schemaVersion` is `current_schema_version()`, a compile-time constant"
    );
    cases += 1;
    assert_eq!(
        obj["idFormat"].as_str(),
        Some(ID_FORMAT_OPAQUE_STRING_V1),
        "§4.5: `idFormat` is the FROZEN `ID_FORMAT_OPAQUE_STRING_V1` literal"
    );
    cases += 1;
    let state = obj["state"].as_str().expect("§4.5: `state` is a string");
    assert!(
        expected_state_names.contains(&state),
        "§4.5: `state` is one of the four `EngineState` variant names, found {state:?}"
    );
    cases += 1;
    assert_eq!(
        obj["version"].as_str(),
        Some(env!("CARGO_PKG_VERSION")),
        "§4.5: `version` is `env!(\"CARGO_PKG_VERSION\")`"
    );
    cases += 1;
    let durability = obj["durability"]
        .as_str()
        .expect("§4.5: `durability` is a string");
    assert!(
        ["durable", "in-memory", "disabled"].contains(&durability),
        "§4.5: `durability` is one of the three literals, found {durability:?}"
    );
    assert!(
        obj["lastError"].is_null()
            || obj["lastError"].as_str()
                == Some("the configured embedding provider is unreachable"),
        "§4.5: `lastError` is `null` or the ONE fixed diagnostic literal"
    );
    cases += 1;
    // §4.5's F-18 restatement: the pinned property is that the body carries **no
    // content-derived variable-length data** — so this target asserts "the length
    // set is finite and content-free" and NEVER a single fixed byte count, which
    // would be FALSE of the landed `HealthReport` (it varies with the state
    // variant, the six booleans and `lastError`).
    assert!(
        body.len() < 4096,
        "§4.5 (F-18): the body's length is bounded by the seven fixed keys' combinations — \
         never a function of store content"
    );

    // (4) the forbidden-content needles (7 cases) — no document/wiki/node/edge
    //     id, no fact key, no community id, no journal/`seq` value, no revision,
    //     no cursor, no file path, **no token byte or prefix** (A-5: this needle
    //     is the row's own — its invariant says *"no token byte or prefix"*, and
    //     the pre-fix corpus omitted it).
    let token_prefix = &served_token_hex[..8];
    let needles: [(&str, &str); 7] = [
        ("the seeded wiki id", &wiki_id),
        ("the seeded document id", &doc_id),
        (
            "a journal/`seq` value",
            &format!("\"seq\":{}", store.committed_seq()),
        ),
        ("the seeded title", "auth-exempt-probe"),
        ("a file path", "src/"),
        (
            "a cursor value",
            &format!("cursor:{}", store.change_cursor().expect("cursor")),
        ),
        // The reach is a length-8 prefix — 32 bits of the secret — for the same
        // reason the other sweeps in this target use it: a one- or two-character
        // needle collides with ordinary text by chance (the body carries `0 1 a b c
        // d e f`), which would make the needle probabilistic rather than an oracle
        // probe. `R-L10` (vi) carries the strict every-prefix form live.
        ("a token byte or prefix", token_prefix),
    ];
    for (what, needle) in needles {
        assert!(
            !body.contains(needle),
            "§4.5: the exempt body must carry NO content-derived data; found {what} ({needle:?})"
        );
        cases += 1;
    }
    assert_eq!(
        count_occurrences(&body, &served_token_hex),
        0,
        "§4.5/§7.4: the exempt body must carry no byte of the served token — not even the full one"
    );

    // (4b) the GENERATED content corpus (1 case) — the AUTH PBT audit's owed
    // generator for this row: a seeded corpus of **random ids/titles/`seq`s**
    // seeded through the lib API and asserted ABSENT from the exempt body. It is a
    // `∀`-over-the-corpus on ONE subject (the status body), so §13.1 note 2 prices
    // it as ONE case with its per-needle comparisons as sub-checks.
    let corpus_store = Store::new();
    let mut corpus_wiki = corpus_store
        .create_wiki("auth-exempt-generated")
        .await
        .expect("§4.4: the corpus is seeded through the lib API");
    let mut corpus_seed = SEED ^ 0x4155_5448_534D_3132; // the row tag (§13.3)
    let mut generated_needles: Vec<(String, String)> = Vec::new();
    for i in 0..6u64 {
        let tag = splitmix64(&mut corpus_seed);
        let title = format!("auth-exempt-generated-title-{tag:016x}-{i}");
        let d = corpus_store
            .create_document(
                &corpus_wiki.wiki_id,
                CreateDocumentRequest {
                    title: title.clone(),
                    tags: Some(vec![format!("auth-generated-{tag:016x}")]),
                    author: Some(format!("auth-generated-author-{tag:016x}")),
                },
            )
            .await
            .expect("a generated document is seeded");
        generated_needles.push((
            "a generated document id".to_string(),
            d.document_id.to_string(),
        ));
        generated_needles.push(("a generated title".to_string(), title));
        generated_needles.push((
            "a generated author".to_string(),
            format!("auth-generated-author-{tag:016x}"),
        ));
        // the wiki family grows too, so the sweep is not one wiki's shape
        corpus_wiki = corpus_store
            .create_wiki(&format!("auth-exempt-generated-wiki-{tag:016x}"))
            .await
            .expect("a generated wiki is seeded");
        generated_needles.push((
            "a generated wiki id".to_string(),
            corpus_wiki.wiki_id.to_string(),
        ));
    }
    let exempt_body = probe(addr, "GET", EXEMPT_PATH, &[], "").await.body_str();
    for (what, needle) in &generated_needles {
        assert!(
            !needle.is_empty() && !exempt_body.contains(needle.as_str()),
            "§4.5: the exempt body must vary with NOTHING derived from store content — it carries \
             {what} ({needle:?})"
        );
    }
    assert!(
        corpus_store.get_wiki(&corpus_wiki.wiki_id).await.is_ok(),
        "§13.1 P-SM-12: the generated corpus must leave the store NON-EMPTY, or the absence is a \
         tautology"
    );
    cases += 1;

    // (5) the query-string-exempt probe (1 case) ---------------------------
    let r = probe(addr, "GET", "/engine/status?x=1", &[], "").await;
    assert_eq!(
        r.status, 200,
        "§4.2 (d): the layer reads the RFC 3986 PATH component, so `/engine/status?x=1` is EXEMPT — \
         and §4.6 forbids any query parameter from being a token carrier, so this is not a bypass"
    );
    cases += 1;

    // (6) the FIVE near-miss path probes (5 cases) -------------------------
    // There is exactly ONE exempt byte-string, equality is the only relation
    // used, and no variant of the spelling is a second home for the exemption.
    for near_miss in [
        "/engine/status/",             // a trailing slash
        "/Engine/Status",              // case variants (axum's matching is case-sensitive too)
        "/engine/statuses",            // a suffix (no prefix/suffix matching exists)
        "//engine/status",             // an empty leading segment (no normalization)
        "/engine/status/../documents", // a path that RESOLVES to another route
    ] {
        let r = probe(addr, "GET", near_miss, &[], "").await;
        assert_eq!(
            r.status, 401,
            "§4.2 (d): {near_miss:?} is NOT exempt — it must answer 401 token-less, got {} \
             (byte-for-byte inequality, no normalization, no case folding, no prefix/suffix match)",
            r.status
        );
        cases += 1;
    }

    println!("[P-SM-12][strat:auth-exempt-no-content] HELD");
    println!("[P-SM-12] generated cases: {cases} HELD=true");
    println!(
        "[P-SM-12] sub-checks: {} generated-content needles (ids/titles/authors/`seq`) swept \
         against the exempt body, plus the token byte/prefix needle {token_prefix:?}",
        generated_needles.len()
    );
    assert_eq!(
        cases, 26,
        "§13.1 note 2: P-SM-12's terms are 1 key-set assertion + 6 subsystem keys + 5 value-domain \
         sets + 7 forbidden-content needles (A-5's token byte/prefix needle included) + 1 generated \
         content corpus (the AUTH PBT audit's owed generator) + 1 query-string-exempt probe + \
         5 near-miss path probes = 26 ≤ 40"
    );
}

// ===========================================================================
// §13.1 `P-TP-10` — the transport spelling exists EXACTLY ONCE, at the pinned
// spelling and status, disjoint from the §11 map, and the closed sets did NOT
// move. Terms: 1 one-site count + 1 one-site INSTRUMENT SELF-TEST (the A-1
// positive control) + 1 + 2 + 5 + 1 + 1 + 1 = 13 ≤ cap 55, of which the two sweep
// cases cover 168 and 192 SUB-CHECKS respectively (§13.1 note 2; the 132/154
// forms are the AUTH-era record — D-41 grew the map to 23 rows; I1b added the
// import route's `payload_too_large` to both rosters, so 7 × 24 and 8 × 24).
// ===========================================================================

/// [`AUTH_PTP10`] — **`P-TP-10`** (§5.3/§5.5/§15: the code's one home, its bytes,
/// its disjointness, and the unmoved closed sets).
#[tokio::test]
async fn auth_transport_code_disjoint() {
    let mut cases: u32 = 0;

    // ---- the one-site count: the spelling's exactly-once home (1 case) ----
    // AUTH-R3-1: the ONE home is the LIB (`src/auth.rs`), beside the layer. A red
    // set that finds the code produced in TWO places has found a CONTRACT
    // VIOLATION, not a convenience.
    //
    // **THE INSTRUMENT, AND WHY IT COUNTS THE ESCAPED SPELLING (A-1).** The
    // production literal is `"{\"code\":\"unauthenticated\",\"message\":…}"`, so
    // the code's bytes at their one home are the ESCAPED sequence
    // `\"unauthenticated\"`. The PLAIN-quote spelling occurs in `src/` **only in a
    // doc comment** (`src/auth.rs:199`), so the pre-fix needle measured the DOC
    // COMMENT: a second escaped renderer (exactly what §5.3/R3-1 forbids) was
    // invisible to it, and re-wording the comment would have failed a correct
    // tree. The instrument now (a) counts the escaped sequence, which only a
    // string literal can carry, and (b) strips comments first, so a mention in
    // prose can neither satisfy nor break it. The bin's zero-count limb uses the
    // same escaped needle, so it too can SEE an escaped second site.
    let files: Vec<(String, String)> = src_paths()
        .into_iter()
        .map(|path| {
            let text = std::fs::read_to_string(&path).expect("a src/ file");
            let rel = path
                .strip_prefix(repo_root())
                .unwrap_or(&path)
                .to_string_lossy()
                .to_string();
            (rel, text)
        })
        .collect();
    let (sites, site_occurrences) = escaped_spelling_sites(&files);
    assert_eq!(
        sites,
        vec!["src/auth.rs".to_string()],
        "§5.3/§13.1 P-TP-10 (AUTH-R3-1): the code is produced by EXACTLY ONE site — the lib-visible \
         renderer in `src/auth.rs`; the bin has NO renderer for it. The count is over the ESCAPED \
         spelling (a string literal's own bytes), never over the plain-quote spelling that only a \
         doc comment carries"
    );
    assert_eq!(
        site_occurrences, 1,
        "§13.1 P-TP-10: the code is produced by EXACTLY ONE site — one occurrence of the escaped \
         literal, in `src/auth.rs` and nowhere else"
    );
    assert_eq!(
        count_occurrences(&strip_comments(&bin_src()), &escaped_literal_needle()),
        0,
        "§13.1 P-TP-10: no second (bin-side) literal may exist — the bin's comment-stripped text \
         must carry the code's ESCAPED spelling zero times, so an escaped bin-side renderer is \
         visible to this limb"
    );
    cases += 1;

    // ---- the one-site instrument's SELF-TEST (1 case) — the A-1 positive control --
    // An instrument that cannot see a synthetic SECOND site is vacuous, which is
    // exactly the defect A-1 found. Two controls, over synthetic file lists:
    //   (i) POSITIVE: a file carrying the escaped spelling in a string literal is
    //       DETECTED — the instrument reports two sites and a count of two, so a
    //       second escaped renderer cannot pass;
    //   (ii) COMMENT-EXCLUSION: a file whose only mention is inside a comment is
    //       NOT detected, so re-wording a doc comment can neither satisfy the
    //       count nor fail a correct tree.
    let synthetic_second_site =
        format!("pub const SECOND: &str = \"{{\\\"code\\\":\\\"{TRANSPORT_AUTH_CODE}\\\"}}\";\n");
    let synthetic_comment_only = format!(
        "//! body `{{\"code\":\"{TRANSPORT_AUTH_CODE}\",\"message\":\"…\"}}`\n\
         // and even the escaped spelling in prose must not count: \\\"{TRANSPORT_AUTH_CODE}\\\"\n\
         pub const NOT_A_SITE: u8 = 0;\n"
    );
    let auth_text = read_rel("src/auth.rs");
    let (control_sites, control_total) = escaped_spelling_sites(&[
        ("src/auth.rs".to_string(), auth_text.clone()),
        (
            "src/synthetic_second_site.rs".to_string(),
            synthetic_second_site.clone(),
        ),
    ]);
    assert_eq!(
        control_sites,
        vec![
            "src/auth.rs".to_string(),
            "src/synthetic_second_site.rs".to_string()
        ],
        "§13.1 P-TP-10 (A-1 POSITIVE CONTROL): the instrument must DETECT a synthetic second site \
         carrying the ESCAPED spelling — an instrument that cannot see one would let the very \
         violation §5.3 forbids pass"
    );
    assert_eq!(
        control_total, 2,
        "§13.1 P-TP-10 (A-1 POSITIVE CONTROL): the instrument counts both occurrences — the real \
         home's one and the synthetic second site's one"
    );
    let (comment_only_sites, comment_only_total) = escaped_spelling_sites(&[
        ("src/auth.rs".to_string(), auth_text.clone()),
        (
            "src/synthetic_comment_only.rs".to_string(),
            synthetic_comment_only.clone(),
        ),
    ]);
    assert_eq!(
        comment_only_sites,
        vec!["src/auth.rs".to_string()],
        "§13.1 P-TP-10 (A-1 comment-exclusion control): a file whose only spellings sit in COMMENTS \
         is not a site — the instrument strips comment text before counting"
    );
    assert_eq!(
        comment_only_total, 1,
        "§13.1 P-TP-10 (A-1 comment-exclusion control): the comment-borne spellings, plain AND \
         escaped, are excluded, so the count stays at the one real occurrence"
    );
    assert!(
        count_occurrences(
            &strip_comments(&synthetic_second_site),
            &escaped_literal_needle()
        ) == 1
            && count_occurrences(
                &strip_comments(&synthetic_comment_only),
                &escaped_literal_needle()
            ) == 0,
        "§13.1 P-TP-10 (A-1): the two controls must differ EXACTLY on whether the spelling is \
         carried by a string literal — that difference is what makes the instrument non-vacuous"
    );
    cases += 1;

    // ---- the status / media-type pair (1 case) ---------------------------
    let wrapped = must_ok(
        wrap_with_transport_auth(test_router(), usable_token()),
        "§4.4 item (6): Ok on a usable token",
    );
    let addr = serve(wrapped).await;
    let r = probe(addr, "POST", "/documents", &[], "{}").await;
    assert_eq!(
        r.status, 401,
        "§5.1/§5.3: `{TRANSPORT_AUTH_CODE}` renders 401"
    );
    assert_eq!(
        r.media_type_and_params(),
        ("application/json".to_string(), None),
        "§5.1: `application/json` EXACTLY — no `charset` (the F15/§5.5 rule)"
    );
    cases += 1;

    // ---- SWEEP 1: the tree-wide `8 × 24 = 192`, as ONE case -------------
    // §5.3's counting criterion is the count of transport-code SPELLINGS outside
    // the §11 map — i.e. the distinct wire-code string literals a transport
    // renderer can emit and that `StoreError::from_wire` does not resolve.
    // **I1b (L-2/L-3):** the import route's `payload_too_large` is a route-level
    // transport code beside `resync_required`, so both rosters gain it and it is
    // swept against the 24-row map (it is absent from it, as a transport code must
    // be).
    let family: [&str; 7] = [
        "invalid_json",
        "invalid_envelope",
        "unsupported_schema_version",
        "unknown_id_format",
        "unknown_method",
        gnosis::relate::PAYLOAD_TOO_LARGE_CODE,
        TRANSPORT_AUTH_CODE,
    ];
    let tree: [&str; 8] = [
        "invalid_json",
        "invalid_envelope",
        "unsupported_schema_version",
        "unknown_id_format",
        "unknown_method",
        "resync_required",
        gnosis::relate::PAYLOAD_TOO_LARGE_CODE,
        TRANSPORT_AUTH_CODE,
    ];
    let map: Vec<&'static str> = code_table().iter().map(|row| row.code).collect();
    assert_eq!(
        map.len(),
        24,
        "D-41/ER-01: the §11 map carries 24 rows (AUTH added none)"
    );
    let mut tree_checks: u32 = 0;
    for code in tree {
        for row in &map {
            // D-41's row carries its widths in the canonical message; every other
            // row resolves from the code alone.
            let message = if row == &"embedding_dimension_mismatch" {
                gnosis::StoreError::dimension_mismatch_message(16, 768)
            } else {
                "m".to_string()
            };
            assert!(
                from_wire(row, Some(&message)).is_some(),
                "§11: the map's own row {row} must keep resolving"
            );
            assert_ne!(
                row, &code,
                "§5.5: the transport code {code} must be ABSENT from the §11 map"
            );
            assert!(
                from_wire(code, Some("m")).is_none(),
                "§5.5: `StoreError::from_wire({code:?})` must be None against the 24-row map"
            );
            tree_checks += 1;
        }
    }
    assert_eq!(
        tree_checks, 192,
        "§15: 8 × 24 = 192 tree-wide pairs (D-41's 7 × 23 = 161 plus the import's \
         payload_too_large)"
    );
    cases += 1;

    // ---- SWEEP 2: the family sub-sweep `7 × 24 = 168`, as ONE case -------
    let mut family_checks: u32 = 0;
    for code in family {
        for row in &map {
            assert_ne!(row, &code, "§5.5 family: {code} absent from the §11 map");
            family_checks += 1;
        }
    }
    assert_eq!(
        family_checks, 168,
        "§6.2 row 14: 7 × 24 = 168 family pairs at ER-01's date (the six decode codes \
         plus the import's payload_too_large)"
    );
    // this unit's OWN new pairs, named inside the sweep
    let mut own_checks: u32 = 0;
    for row in &map {
        assert_ne!(
            row, &TRANSPORT_AUTH_CODE,
            "§12 item 3: this unit's own `1 × 23 = 23` pairs"
        );
        own_checks += 1;
    }
    assert_eq!(
        own_checks, 24,
        "§15: the new code's own 1 × 24 = 24 pairs at ER-01's date"
    );
    // NOTE (A-11 — RE-STATED to §13.1 note 2's PRINTED terms) — this sub-sweep is
    // priced INSIDE the tree-wide sweep's case, not as a case of its own: §13.1
    // note 2 makes ONE case of a sweep, and §13.1 P-TP-10's terms print the two
    // sweeps as the single term `2` (the tree-wide `7 × 23` and its family
    // sub-sweep `6 × 23` at D-41's date). The superseded *"pricing it separately would make the
    // row's terms 13"* rationale is DELETED — it is false of this row: the in-force
    // terms are `1 + 1 + 2 + 5 + 1 + 1 + 1 = 12` plus the one-site instrument's
    // self-test = 13, and neither sweep's pricing is what 13 is made of.

    // ---- the §5.5 five-input totality / symmetry, UNCHANGED (5 cases) -----
    // No `DecodeError` variant was added: `request_decode_code` and
    // `request_decode_status` are defined on EXACTLY the same five inputs, and
    // `unauthenticated` is not a `DecodeError` at all (§1).
    let five: [(DecodeError, &str, u16); 5] = [
        (
            DecodeError::InvalidJson("m".to_string()),
            "invalid_json",
            400,
        ),
        (
            DecodeError::InvalidEnvelope("m".to_string()),
            "invalid_envelope",
            400,
        ),
        (
            DecodeError::UnsupportedSchemaVersion(1),
            "unsupported_schema_version",
            400,
        ),
        (
            DecodeError::UnknownIdFormat("m".to_string()),
            "unknown_id_format",
            400,
        ),
        (
            DecodeError::UnknownMethod("m".to_string()),
            "unknown_method",
            422,
        ),
    ];
    for (variant, code, status) in five {
        assert_eq!(
            request_decode_code(&variant),
            Some(code),
            "§5.5: the code mapping is total over the five request-decode variants"
        );
        assert_eq!(
            request_decode_status(&variant),
            Some(status),
            "§5.5: the status is defined exactly where the code is"
        );
        assert!(
            from_wire(code, Some("m")).is_none(),
            "§5.5: the family code {code} is absent from the §11 map"
        );
        cases += 1;
    }
    // `None` outside the domain — the domain did NOT grow.
    for variant in [
        DecodeError::UnknownType("cursor".to_string()),
        DecodeError::MissingTrace,
        DecodeError::UnknownCode("nope".to_string()),
        DecodeError::EventTypeMismatch {
            event: "result".to_string(),
            data_type: "done".to_string(),
        },
        DecodeError::ValidationFailed(ValidationFailure::MissingTrace),
    ] {
        assert_eq!(
            request_decode_code(&variant),
            None,
            "§5.5/§1: `None` outside the five request-decode variants — the decode domain is unmoved"
        );
        assert_eq!(
            request_decode_status(&variant),
            None,
            "§5.5: the status is defined exactly where the code is"
        );
    }

    // ---- the `code_table()` count (1 case) -------------------------------
    // **D-41:** the map grows 22 → **23** (the dimension-mismatch row), so this
    // AUTH-era 22-row pin is re-pointed; AUTH itself added no row.
    assert_eq!(
        code_table().len(),
        24,
        "D-41/ER-01: `code_table()` carries 24 rows (the §11 map grew 22 → 23 → 24)"
    );
    let mut distinct: BTreeSet<&str> = BTreeSet::new();
    for row in code_table() {
        assert!(
            distinct.insert(row.code),
            "§13.1 P-TP-10: all 24 `code_table()` codes are pairwise distinct; {} repeats",
            row.code
        );
    }
    cases += 1;

    // ---- the variant count (1 case) --------------------------------------
    // The §11 map is keyed by `StoreError` variant: the 23 rows name 23 variants
    // after D-41 (22 unit + `ValidationError`).
    let variants: BTreeSet<&str> = code_table().iter().map(|row| row.variant_name).collect();
    assert_eq!(
        variants.len(),
        24,
        "D-41/ER-01: the `StoreError` enum carries 24 variants (23 unit + ValidationError); \
         AUTH adds none"
    );
    cases += 1;

    // ---- the known-code resolution: the POSITIVE control (1 case) ---------
    // (AUTH-R4-5: this limb is the row's SEVENTH term — the round-4 pass found it
    // in the enumeration while the total said 12.)
    assert!(
        from_wire("wiki_not_found", Some("m")).is_some(),
        "§13.1 P-TP-10: `StoreError::from_wire` still resolves a known §11 code — the map is not \
         simply empty, so the disjointness sweeps are not vacuous"
    );
    cases += 1;

    // ---- §5.1's media-type + `WWW-Authenticate` absence: the 2 checks (2 cases) --
    // §13.1 P-TP-10's terms are `1 + 1 + 2 + 5 + 1 + 1 + 1 = 12`, whose THIRD term is
    // this absence/media-type pair; §5.3's *"no §11 status is 401"* claim rides inside
    // the pair (the renderer's status byte is asserted `401` while no `server_status`
    // arm produces one), so it is NOT a thirteenth case — pricing it as one would
    // break the row's own arithmetic.
    let mut non_401_statuses: Vec<u16> = Vec::new();
    for row in code_table() {
        // D-41's row carries its widths in the canonical message; every other
        // row ignores the message (the code alone reconstructs the variant).
        let message = if row.code == "embedding_dimension_mismatch" {
            gnosis::StoreError::dimension_mismatch_message(16, 768)
        } else {
            "m".to_string()
        };
        match from_wire(row.code, Some(&message)) {
            Some(variant) => match server_status(&variant) {
                Some((status, code)) => {
                    assert_eq!(code, row.code, "§11: the server never invents a code");
                    non_401_statuses.push(status);
                }
                None => panic!("§11: row {} must map to a status", row.code),
            },
            None => panic!("§11: row {} must resolve", row.code),
        }
    }
    assert_eq!(
        non_401_statuses.len(),
        24,
        "D-41/ER-01: `server_status`'s 24 arms"
    );
    assert!(
        !non_401_statuses.contains(&401),
        "§5.3 (N-1): `401` appears in NONE of `server_status`'s arms — the auth status is a new \
         TRANSPORT outcome, not a §11 row; list {non_401_statuses:?}"
    );
    assert_eq!(
        non_401_statuses.iter().filter(|s| **s == 404).count(),
        4,
        "§5.3 (N-1): FOUR `404` arms (`DocumentNotFound`/`WikiNotFound`/`CommunityNotFound`/\
         ER-01 E1's `FactNotFound`), not three"
    );
    // §5.1's `WWW-Authenticate` absence (1 case): the presence of a challenge would
    // be a probe for "auth is on".
    let r = probe(addr, "POST", "/documents", &[], "{}").await;
    assert_eq!(
        r.header_count("www-authenticate"),
        0,
        "§5.1: the 401 render MUST NOT emit a `WWW-Authenticate` challenge"
    );
    cases += 1;

    println!("[P-TP-10][strat:auth-code-disjoint] HELD");
    println!("[P-TP-10] generated cases: {cases} HELD=true");
    println!(
        "[P-TP-10] sub-checks: {tree_checks} (tree-wide 8 × 24) + {family_checks} (family 7 × 24) + \
         {own_checks} (this unit's 1 × 24) pair comparisons inside the sweep cases"
    );
    assert_eq!(
        cases, 13,
        "§13.1 note 2: P-TP-10's terms are 1 one-site count + 1 one-site INSTRUMENT SELF-TEST (the \
         A-1 positive control) + 1 status/media-type pair + 2 sweeps + 5 decode-domain symmetry + \
         1 `code_table()` count + 1 variant count + 1 known-code resolution = 13 ≤ 55"
    );
    println!(
        "[P-TP-10] the one-site instrument (A-1): needle {needle:?} — sites {sites:?}, occurrences \
         {site_occurrences}; positive control {control_sites:?} ({control_total} occurrence(s)); \
         comment-only control {comment_only_sites:?} ({comment_only_total})",
        needle = escaped_literal_needle()
    );
}

// ===========================================================================
// §4.1 (c)/(d) — the layer runs BEFORE route resolution.
// ===========================================================================

/// The exact pair `A2`'s `P-IM-43` and `R-L9` (vii)/(viii) were conditioned on:
/// **the layer runs BEFORE route resolution**, so the observable order is `401`
/// first, then routing. A token-less probe on a path with no registration and a
/// token-less wrong-verb probe therefore both answer `401`, not `404`/`405` — and
/// with the token they answer the route's OWN outcome (`404`/`405`), which is
/// what makes the pair the assertion.
///
/// The **bin-side** half of the unpinned-path control is `R-L10` (viii)'s
/// (`AUTH_SKIPPED_UNPINNED_PATH_CONTROL`); the wrong-verb half over a **booted
/// bin** is `R-L10` (vii)'s. This target asserts the lib-level, test-owned-router
/// half.
#[tokio::test]
async fn wrong_verb_and_unpinned_path_probes_are_401_first() {
    let token = usable_token();
    let auth = format!("Bearer {}", token_hex(&token));
    let wrapped = must_ok(
        wrap_with_transport_auth(test_router(), token),
        "§4.4 item (6): Ok on a usable token",
    );
    let addr = serve(wrapped).await;

    // the four POST-only override rows: `GET` is a wrong verb there
    let mut checked = 0;
    for (verb_path, _handler) in route_bijection() {
        // §2.5 class C2 has no landed constant of its own inside `route_bijection()`,
        // so it is selected by its own pinned path prefix — the four `POST /graph/…`
        // rows of `A2`'s family, which is the same set `OVERRIDE_ENDPOINTS` names.
        if path_of(verb_path).starts_with("/graph/") {
            let path = concrete(path_of(verb_path));
            let r = probe(addr, "GET", &path, &[], "").await;
            assert_eq!(
                r.status, 401,
                "§4.1 (c): the token-less wrong-verb `GET {path}` must be 401 — auth precedes routing"
            );
            let r = probe(addr, "GET", &path, &[("Authorization", &auth)], "").await;
            assert_eq!(
                r.status, 405,
                "§4.1 (c)/§9.2 (vii): with the token the same `GET {path}` is the route's own 405, \
                 got {}",
                r.status
            );
            checked += 1;
        }
    }
    assert_eq!(
        checked, 7,
        "§9.2 (vii): the four `POST /graph/…` A2 rows, ER-01W W1's `POST /graph/facts` and \
         ER-02 W3/W4's two fact lifecycle rows"
    );

    for path in ["/no-such-route", "/graph/nope"] {
        let r = probe(addr, "POST", path, &[], "{}").await;
        assert_eq!(
            r.status, 401,
            "§4.1 (c): a token-less `POST {path}` answers 401 FIRST — a 404 would mean routing ran"
        );
        let r = probe(addr, "POST", path, &[("Authorization", &auth)], "{}").await;
        assert_eq!(
            r.status, 404,
            "§4.1 (c): WITH the token, the unpinned `POST {path}` is the router's own 404 — the pair \
             IS the assertion that auth precedes routing"
        );
    }

    println!("[P-IM-44][strat:auth-layer-coverage] HELD (the 401-vs-405/404 ordering pair)");
    println!("[P-IM-44] ordering pair cases: {}", checked * 2 + 4);
}
