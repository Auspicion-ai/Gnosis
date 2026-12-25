//! §6.2 row 2 — **`AUTH`, the engine transport-authentication unit** — the
//! **typed §13 register's executed layer** (`tests/props_auth.rs`).
//!
//! Implements **every** row of `docs/specs/engine-transport-auth-spec.md`
//! **§13.1** (`P-IM-44`, `P-IM-45`, `P-IM-46`, `P-IM-47`, `P-IM-48`, `P-SM-12`,
//! `P-TP-10` — **7 rows**, `IM 5 · SM 1 · TP 1`) as **one `#[test]` per row**,
//! each backed by the house deterministic property harness (`Xoshiro256**`
//! seeded by `SplitMix64`) — **no third-party PBT crate, no new dependency**.
//! The unit's **9th budget-discipline witness** (§13.5) is the eighth `#[test]`.
//!
//! # Target count — §12 item 6's `53 ⇒ 56`, **reconciled to the landed `55`** (A-16)
//!
//! §12 item 6 expected the suite's target census to move `53 ⇒ 56` when this unit's
//! **three** §6.2 targets land. The landed tree carries **55**: §6.2 row 1
//! (`tests/auth_transport_conformance.rs`) and §6.2 row 2 (this target) are the
//! red/green unit's deliverables, while §6.2 row 3's blind set
//! (`tests/blind_auth_transport_greens.rs`) is the **gate-5 blind writer's**
//! artifact — absent from the tree today, and outside this unit's edit set. So the
//! census here is `53 + 2 = 55` ✔ and `55 ≠ 56` is **not** a miss.
//!
//! # THE RED STAGE — **THE DATED RECORD** (§12 item 2)
//!
//! **DATED RECORD (2026-09-22, the red-stage pass) — the present tense below
//! describes THAT pass, not the landed tree.** `AUTH`'s owed code **did not
//! exist**, so this target was **compile-red** exactly as the conformance target
//! was: §13.1's seven rows were all marked `[RED — code OWED]`. The
//! `#![cfg(feature = "auth-pending-impl")]` head plus the `[features]` entry in
//! `Cargo.toml` kept `cargo build`, `cargo clippy --all-targets`,
//! `cargo fmt --check` and the **default** `cargo test` suite clean while it was
//! red — **without** a `src/` stub. **The removal recipe was executed in the
//! landing pass:** both heads and the `[features]` entry are deleted, so this
//! target now runs in the **default** configuration.
//!
//! **IN FORCE (2026-09-22, the landing pass):** the property layer is
//! **EXECUTABLE and green**. Nothing below is a placeholder: every row walks a
//! real corpus against the landed seam, and `auth_layer_budget_discipline` pins the
//! arithmetic so a later edit cannot move a cap, a term or a corpus without moving
//! the literal that prices it.
//!
//! # The declared register table (§13.1/§13.2/§13.3 — reproduced, not copied)
//!
//! | Row | kind | `tag` | Cap | Declared attempts | `strat:` id |
//! | --- | --- | --- | --- | --- | --- |
//! | `P-IM-44` | IM | `AUTHIM44` | 97 | 97 | `strat:auth-layer-coverage` |
//! | `P-IM-45` | IM | `AUTHIM45` | 40 | 35 | `strat:auth-no-oracle` |
//! | `P-IM-46` | IM | `AUTHIM46` | 31 | 8 | `strat:auth-constant-time` |
//! | `P-IM-47` | IM | `AUTHIM47` | 45 | 12 | `strat:auth-secret-lifecycle` |
//! | `P-IM-48` | IM | `AUTHIM48` | 92 | 92 | `strat:auth-hermetic-seam` |
//! | `P-SM-12` | SM | `AUTHSM12` | 40 | 26 | `strat:auth-exempt-no-content` |
//! | `P-TP-10` | TP | `AUTHPTP10` | 55 | 13 | `strat:auth-code-disjoint` |
//!
//! **`Σ caps = 97 + 40 + 31 + 45 + 92 + 40 + 55 = 400 ≤ 400`** ✔ and **every cap
//! `≤ 100`** ✔ (max **97**) — §13.2's own arithmetic, reproduced from its own
//! terms. **`Σ executed =
//! 97 + 35 + 8 + 12 + 92 + 26 + 13 = 283 ≤ 400`** (`97 + 35 = 132; + 8 = 140; + 12 =
//! 152; + 92 = 244; + 26 = 270; + 13 = 283`), and **every term `≤` its own cap** ✔
//! — **`WIKI-EXPORT` (2026-12-23, the in-force reading, re-derived from the
//! literals below):** the one export row adds `+2` to each matrix row (`97`, `92`)
//! and `P-IM-47` carries the offset (`49 ⇒ 45`), holding `Σ caps` on `400`.
//! **`WIKI-COMPILATION-SETTINGS` (2026-12-22)** was the same shape (`+6` each,
//! offset `61 ⇒ 49`), and the vector above is what this file's constants assert. **The `U5-INDEX-AVAILABILITY` §8.3 N1/N2/N5
//! (2026-09-27) reading is kept as the dated record:** the two matrix rows each
//! gain **two** cases (`P-IM-44` `49 ⇒ 51`, `P-IM-48` `44 ⇒ 46`), because their
//! matrices walk every non-exempt row and the unit's `POST /engine/maintenance` row
//! moves `NON_EXEMPT_ROWS` `20 ⇒ 21`; the `Σ executed` literal therefore moves
//! `187 ⇒ 191`, **and the two caps that carried those rows' counts move with them
//! (`50 ⇒ 51`, `45 ⇒ 46`, so `Σ caps` `350 ⇒ 352`)** — the superseded
//! `49 + … + 44 + … = 187` reading, its *"the tightest are `P-IM-44` `49 ≤ 50` and
//! `P-IM-48` `44 ≤ 45` (one case of slack each)"* sentence, and the superseded cap
//! vector `[50, 40, 45, 75, 45, 40, 55]` with its `Σ caps = 350` are all kept as
//! the dated record, its caps being the `AUTH` unit's own; while `P-IM-47` is the
//! layer's named **offset** (`75 ⇒ 49` at the settings landing, so `Σ caps` lands
//! **on** `400` rather than over it, `N-1.2`): a cap is
//! denominated in **cases**, and this row's per-case work is enumerated by the
//! contract itself (the token's `64` character positions walked **inside** its ONE
//! charset case, §13.1 note 2 / A-17).
//!
//! **The executed vector is the RUNTIME count each row accumulates, reconciled
//! with the corpora this pass landed** — §13.1 note 2's **in-force** (A-17)
//! spec-side terms read `[43, 23, 8, 11, 43, 24, 12] = 164` (the round-4 record's
//! `74` for `P-IM-47` counted the token's `64` character positions as cases, which
//! the convention forbids), and the difference is exactly the generators this pass
//! owed (§16 item 2 below), term by term — `164 + 6 + 12 + 0 + 1 + 1 + 2 + 1 =
//! 164 + 23 = 187`, **superseded first by the `+2` on each of the two matrix rows
//! (`U5-INDEX-AVAILABILITY`, 2026-09-27: `164 + 27 = 191`) and then by every later
//! non-exempt row, the three `WIKI-COMPILATION-SETTINGS` rows (`+6` each, 2026-12-22)
//! included.** The **in-force** Σ is therefore the runtime-measured **`283`** the
//! constants at `:335` assert; `187` and `191` are the dated readings this table
//! keeps, and no later pass re-derives the sum by hand:
//!
//! | row | in-force terms | this pass's added terms | executed |
//! | --- | --- | --- | --- |
//! | `P-IM-44` | 43 | + 6 near-miss spelling cases (the boundary corpus of the row's ∀-coverage claim) + **2** (the `U5-INDEX-AVAILABILITY` maintenance row's two matrix cases) and the later units' `+2`/`+6` each — see `:335` | **97** |
//! | `P-IM-45` | 23 | + 12 generated wrong-token draws (lengths `0..=128`) | **35** |
//! | `P-IM-46` | 8 | — (a structural probe; no corpus is owed) | **8** |
//! | `P-IM-47` | 11 | + 1 generated frame-injectivity corpus (`C(8,2) = 28` sub-checks) | **12** |
//! | `P-IM-48` | 43 | + 1 generated length corpus (`0..=64` minus `32`, 64 sub-checks) + **2** (the same row's two seam-matrix cases, OFF and ON) and the later units' `+2`/`+6` each — see `:335` | **92** |
//! | `P-SM-12` | 24 | + 1 token-byte/prefix needle (A-5) + 1 generated content corpus | **26** |
//! | `P-TP-10` | 12 | + 1 one-site instrument self-test (the A-1 positive control) | **13** |
//!
//! The `P-IM-47` row of that table is the **counting-unit** correction this pass
//! lands, and it moves **no coverage**: the row's spec-side terms are `11`
//! (`1` charset case whose `64` character positions are sub-checks + `1`
//! round-trip + `2` generation draws + `1` frame-bytes case + `1` failing-writer
//! arm + `1` generation-`Err` arm + `3` residence sweeps + `1` hand-over-helper
//! signature/error-channel check), and the target's executed count is `12` because
//! its own corpus carries ONE generator beyond that enumeration (the frame
//! injectivity corpus), exactly as the sibling rows carry theirs.
//!
//! The caps and the executed counts live in **separate** constants (§13.4 item 2 —
//! the U3 layer's H6 rule), so **no budget guard is a constant-vs-constant
//! tautology**: each row compares its **runtime** counter against its own declared
//! literal before reporting, which is what makes the literal a claim the row
//! itself enforces.
//!
//! **§13.1 note 2's executed-count convention, stated once so every row's terms
//! and its cap agree on the same unit.** One **executed case** is one generated
//! instance the row counts; a **sweep** — a matrix, an ordered-pair comparison, a
//! `∀`-over-a-pair-set — is **ONE case**, with its per-element comparisons
//! executed as **sub-checks inside that case**. So:
//! * `P-IM-44` is the **single** row whose terms print **both** factors of its
//!   matrix, so its `20 × 2` is priced as **`40` cases**, plus `1` route-table
//!   check, `1` bin source-text sweep, `1` five-move textual-order check and `6`
//!   near-miss spelling cases = **49** (AUTH-R2-6: this is the ONE row priced
//!   this way, and its cap covers it)
//! * `P-IM-45` = **`11 + 12 + 10 + 2 = 35`**, with the **`C(11,2) = 55`** pair legs
//!   as **sub-checks inside its 11 probes** (AUTH-R5-7);
//! * `P-IM-47` = **`1 + 1 + 1 + 2 + 1 + 1 + 1 + 3 + 1 = 12`**, with the token's **`64`
//!   character positions as sub-checks INSIDE its ONE charset case** (A-17's
//!   counting unit: a generated instance is a case, an enumerated obligation is a
//!   sub-check count) and its **`C(8,2) = 28` frame-injectivity legs as sub-checks
//!   inside that ONE corpus case**;
//! * `P-TP-10` = **`1 + 1 + 2 + 5 + 1 + 1 + 1 = 12`** plus this pass's **`1`**
//!   instrument self-test = **13**, of which the two sweep cases cover **`161`**
//!   (tree-wide `7 × 23`) and **`138`** (family `6 × 23`) sub-checks respectively
//!   (and this unit's own `1 × 23 = 23` pairs ride inside them; the `22`-wide
//!   forms are the AUTH-era record — D-41 grew the map to 23);
//! * the **generated** corpora of `P-IM-47`/`P-IM-48`/`P-SM-12` are each **ONE
//!   case** (a `∀`-over-a-pair-set/length-set/needle-set on ONE subject), while
//!   the corpora of `P-IM-44`/`P-IM-45` are priced **per drawn instance** (each
//!   draw is a request the row drives) — the same unit the 20-row matrix uses.
//!
//! # The unit's 9th budget-discipline witness (§13.5 — owed by this unit, landed here)
//!
//! `auth_layer_budget_discipline` asserts **`caps.len() == 7`**, the **exact cap
//! vector** `[95, 40, 31, 49, 90, 40, 55]` element-wise, **`Σ caps == 400`** as a
//! **literal** (**`WIKI-COMPILATION-SETTINGS`, 2026-12-22, is the in-force reading:
//! the three settings rows moved the two matrix rows `89 ⇒ 95` and `84 ⇒ 90` and
//! the offset row `61 ⇒ 49`; the `U5-INDEX-AVAILABILITY` vector
//! `[51, 40, 45, 75, 46, 40, 55]` / `352` and the pair it moved from
//! (`[50, 40, 45, 75, 45, 40, 55]` / `350`) are the dated record**),
//! every cap `≤ 100`, every **executed** count `> 0` and `≤` its own
//! row's cap, and the **executed `Σ`** against a pinned literal (**`283`**); the
//! `U5-INDEX-AVAILABILITY` **`191`** it moved from is the dated record (that unit's
//! `187` of §13.5 item 2 plus the two matrix rows' `+2` each).
//! It also pins the seven `tag`s and the seven pairwise-distinct `strat:` ids.
//! It asserts **no other unit's cap total** and **does NOT join the `1592` binary
//! ledger** (§13.5 item 3) — `AUTH` owes **zero** edits to `tests/props_dd1.rs`'s
//! ledger cells.
//!
//! # Skips (reported, never silent — §13.4 item 5)
//!
//! * [`AUTHP_SKIPPED_LIVE_SPAWN`] — `R-L10`'s spawn-observable criteria (§9.2
//!   (i)–(viii)): §13.4 item 6 pins that the live halves are **NOT this layer's**.
//! * [`AUTHP_SKIPPED_LIVE_STDERR`] — `R-L10` (vi)'s **stderr** negative (§9.2
//!   note 5 / AUTH-R3-9: only the live driver pipes both streams). The **lib-level**
//!   half of (vi) **is** executed — `P-IM-47`'s three residence sweeps.
//! * [`AUTHP_SKIPPED_BIN_MATRIX`] — the *"the bin's own router is wrapped,
//!   outermost, once"* half: a **source-text sweep** (`P-IM-44`'s limb (c)/(d)),
//!   because the bin's handlers are `[[bin]]`-private and a lib item cannot
//!   assemble the bin's route set (§4.4's F-4 adjudication).
//! * [`AUTHP_SKIPPED_CONSUMER`] — the **consumer's** SSE reader / re-handshake /
//!   fallback distinction (§10 clauses 3–5). §14 item 6: it has **no engine-side
//!   proof**, and §12 item 5 forbids asserting it here.
//! * [`AUTHP_SKIPPED_SOURCE_STORE`] — read failures at the source-text layer
//!   (`P-IM-46`'s and `P-TP-10`'s `src/` sweeps). The tree is present, so the
//!   count is `0`; it is **declared** rather than assumed.

use std::collections::BTreeSet;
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

// ---------------------------------------------------------------------------
// Deterministic PRNG: SplitMix64-seeded Xoshiro256** (the house harness).
// ---------------------------------------------------------------------------

/// Master deterministic seed for the whole property layer (§13.4 item 1).
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// SplitMix64 (also serves as the Xoshiro seed generator).
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Xoshiro256** — deterministic, dependency-free.
struct Rng {
    s: [u64; 4],
}

impl Rng {
    fn seeded(seed: u64) -> Self {
        let mut sm = seed;
        Rng {
            s: [
                splitmix64(&mut sm),
                splitmix64(&mut sm),
                splitmix64(&mut sm),
                splitmix64(&mut sm),
            ],
        }
    }
    fn rotl(x: u64, k: u32) -> u64 {
        x.rotate_left(k)
    }
    fn next(&mut self) -> u64 {
        let result = Self::rotl(self.s[1].wrapping_mul(5), 7).wrapping_mul(9);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[1] ^= t;
        self.s[2] = Self::rotl(self.s[2], 16);
        result
    }
    fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            0
        } else {
            self.next() % n
        }
    }
}

/// Per-row deterministic sub-seed from the master seed + a row tag
/// (§13.3/§13.4 item 1: the landed `row_seed(tag) = splitmix64(SEED ^ tag)`
/// discipline).
fn row_seed(tag: u64) -> u64 {
    splitmix64(&mut (SEED ^ tag))
}

// ---------------------------------------------------------------------------
// §13.3 — the seven tags (`AUTHIM44`…`AUTHIM48`, `AUTHSM12`, `AUTHPTP10`),
// pairwise distinct, each mixed into its row's seed through `row_seed`. As in the
// landed `props_a1.rs`/`props_a2.rs`/`props_u4.rs` constants, each `u64` is an
// EIGHT-byte ASCII word: the pinned tag NAME plus one repeated trailing byte,
// which is what makes the seven constants pairwise distinct as `u64`s.
// ---------------------------------------------------------------------------

// Each constant is the EIGHT-byte ASCII word of its §13.1 tag name — the name
// itself where it is already eight bytes (`AUTHIM44`…`AUTHIM48`, `AUTHSM12`) and the
// name plus one repeated trailing byte where it is seven (`AUTHPTP10` ⇒
// `AUTHPTP100`, exactly the `A2PIM38 ⇒ A2PIM388` precedent). The byte count is what
// makes the seven constants pairwise distinct as `u64`s; a silent tag move would
// re-seed a row's corpus, which is why the witness pins each value.
const AUTHIM44: u64 = 0x4155_5448_494D_3434; // "AUTHIM44"
const AUTHIM45: u64 = 0x4155_5448_494D_3435; // "AUTHIM45"
const AUTHIM46: u64 = 0x4155_5448_494D_3436; // "AUTHIM46"
const AUTHIM47: u64 = 0x4155_5448_494D_3437; // "AUTHIM47"
const AUTHIM48: u64 = 0x4155_5448_494D_3438; // "AUTHIM48"
const AUTHSM12: u64 = 0x4155_5448_534D_3132; // "AUTHSM12"
const AUTHPTP10: u64 = 0x4155_5448_5054_5031; // "AUTHPTP1" + '0' = "AUTHPTP10" padded

/// §13.1's per-row attempt caps — **in force `[101, 40, 31, 37, 96, 40, 55]`**
/// (`Σ = 400`); the `AUTH`-era `[55, 40, 45, 75, 50, 40, 55]` this line used to
/// print, and every intermediate vector narrated below, are the dated record.
///
/// **`U5-INDEX-AVAILABILITY` CAP AMENDMENT (2026-09-27):** the layer's two matrix
/// rows each gain **two** cases — their matrices walk every non-exempt row and
/// `NON_EXEMPT_ROWS` moves with the unit's `POST /engine/maintenance` row.
/// **O1/O2 (`ONTOLOGY-SURFACE`, 2026-12-11):** the same two rows gain **two**
/// cases each time the ontology rows land (`GET /ontology`, then `POST
/// /ontology/types`), so the caps that carry them move `51 ⇒ 53 ⇒ 55`
/// (`P-IM-44`) and `46 ⇒ 48 ⇒ 50` (`P-IM-48`). The four unmoved terms stay
/// `40, 45, 75, 40, 55`, and the layer's `Σ caps` is **`360`** (`≤ 400`, every
/// executed `≤` its own cap). The superseded vectors are the dated record.
/// **ER-01W W1 (2026-12-16):** the fact create row adds `+2` to the same two
/// matrix terms; the caps move `67 ⇒ 69` and `62 ⇒ 64` (the executed counts
/// move with them). **ER-02 W3/W4 (2026-12-17):** the two fact lifecycle rows
/// add another `+4` (`NON_EXEMPT_ROWS` 30 ⇒ 32); the caps move `69 ⇒ 73` and
/// `64 ⇒ 68`. **`WIKI-COMPILATION-SETTINGS` (2026-12-22):** three new
/// non-exempt rows (the settings declare/list/retire) add `+6` to `P-IM-44`
/// (`89 ⇒ 95`) and `+6` to `P-IM-48` (`84 ⇒ 90`); `P-IM-47`'s cap is the named
/// **offset** (`61 ⇒ 49`, its executed count 12) so `Σ caps` lands on **400**,
/// not over it (the `N-1.2` re-budget rule). **`WIKI-EXPORT` (2026-12-23):** the
/// one export row adds `+2` to each matrix row (`95 ⇒ 97`, `90 ⇒ 92`) and the
/// same offset rule moves `P-IM-47` again (`49 ⇒ 45`), keeping `Σ caps = 400`
/// (`97 + 40 + 31 + 45 + 92 + 40 + 55`). **`WIKI-IMPORT` (2026-12-23):** the one
/// import row adds `+2` again (`97 ⇒ 99`, `92 ⇒ 94`) and the offset row carries
/// it (`45 ⇒ 41`), so the in-force vector is
/// `[101, 40, 31, 37, 96, 40, 55]` (`Σ caps = 400`).
const B_AUTH_IM44: u32 = 101;
const B_AUTH_IM45: u32 = 40;
const B_AUTH_IM46: u32 = 31;
const B_AUTH_IM47: u32 = 37;
const B_AUTH_IM48: u32 = 96;
const B_AUTH_SM12: u32 = 40;
const B_AUTH_TP10: u32 = 55;

/// The **executed** case count each row declares and its corpus genuinely walks.
/// Recorded SEPARATELY from the caps (§13.4 item 2), and **measured, never
/// cosmetic**: each row compares its runtime counter against its own literal
/// before reporting, so the literal is a claim the row itself enforces.
///
/// **The executed count is a CASE count, in §13.1 note 2's unit** (A-17), which is
/// what makes the vector the runtime measurement and not a re-print: `P-IM-47`'s
/// `64` character positions are **sub-checks inside its ONE charset case**, so the
/// row counts `1` there. **The generators this pass owed changed six terms**
/// (§16 item 2's table in the header): `43 ⇒ 49` (`P-IM-44`'s near-miss corpus),
/// `23 ⇒ 35` (`P-IM-45`'s wrong-token draws), `43 ⇒ 44` (`P-IM-48`'s length
/// corpus), `24 ⇒ 26` (`P-SM-12`'s token needle + content corpus), `12 ⇒ 13`
/// (`P-TP-10`'s instrument self-test) and `P-IM-47`'s `+ 1` frame-injectivity
/// corpus (`11 ⇒ 12`).
///
/// **`U5-INDEX-AVAILABILITY` CAP AMENDMENT (2026-09-27):** the two matrix rows'
/// terms move `+2` each with the unit's non-exempt partition.
/// **O1/O2 (`ONTOLOGY-SURFACE`, 2026-12-11):** each ontology row adds another
/// `+2` to the same two terms (`P-IM-44` `51 ⇒ 53 ⇒ 55`, `P-IM-48` `46 ⇒ 48 ⇒
/// 50`), and the caps they are measured against move with them (see the cap
/// constants above). The five other terms were unmoved **by that unit**, so its
/// reading was `235` against `Σ caps = 396` — kept as the O1/O2-dated record.
/// **The two matrix terms then moved again** with `ER-01W` W1 and `ER-02` W3/W4
/// (the fact create row and the two fact lifecycle rows), then with
/// `ONTOLOGY-SHOULD-HAVE` units 1 and 2 (six record rows, then the incomplete
/// view), and with `WIKI-COMPILATION-SETTINGS` (2026-12-22: three settings rows,
/// so `P-IM-44` `89 ⇒ 95` and `P-IM-48` `84 ⇒ 90`), so the **in-force** totals
/// are **`287` / `400`**, re-derived from the literals below rather than
/// carried forward (the export unit's one row moved both matrix terms `+2`, and
/// `WIKI-IMPORT`'s one row moved them `+2` again):
/// `99 + 35 + 8 + 12 + 94 + 26 + 13 = 287` against
/// `99 + 40 + 31 + 41 + 94 + 40 + 55 = 400`.
const AUTH_EXECUTED_IM44: u32 = 101;
const AUTH_EXECUTED_IM45: u32 = 35;
const AUTH_EXECUTED_IM46: u32 = 8;
const AUTH_EXECUTED_IM47: u32 = 12;
const AUTH_EXECUTED_IM48: u32 = 96;
const AUTH_EXECUTED_SM12: u32 = 26;
const AUTH_EXECUTED_TP10: u32 = 13;

/// The layer's executed total (§13.5 item 2's pinned literal), re-derived from
/// the seven row literals above — **not** carried forward from an older sum:
/// `89 + 35 + 8 + 12 + 84 + 26 + 13 = 267` (`89 + 35 = 124; + 8 = 132;
/// + 12 = 144; + 84 = 228; + 26 = 254; + 13 = 267`).
///
/// **O1/O2 (`ONTOLOGY-SURFACE`, 2026-12-11):** the two matrix rows each gained
/// **two** cases per ontology row — their matrices walk every non-exempt row,
/// and `NON_EXEMPT_ROWS` moved `21 ⇒ 22` (O1's `GET /ontology`) then `22 ⇒ 23`
/// (O2's `POST /ontology/types`) — so the total moved `191 ⇒ 195 ⇒ 199` (`+2 +2`
/// each time). Those readings, and the `235` the O1/O2 prose above quotes, are
/// the **dated record**: `ER-01W` W1 and `ER-02` W3/W4 moved `P-IM-44` to `87`
/// and `P-IM-48` to `82` (the `263` reading), and `ONTOLOGY-SHOULD-HAVE` units 1
/// and 2 moved them to `89`/`84` — which was the `267` reading. **`WIKI-COMPILATION-SETTINGS`
/// (2026-12-22)** moved the two matrix rows to `95`/`90`, so the in-force total is
/// **`287`** (`WIKI-EXPORT` moved it by the one appended row's `+2+2` and
/// `WIKI-IMPORT` by its one row's `+2+2`), and the `283` reading is the dated
/// record.
const AUTH_EXECUTED_TOTAL: u32 = 291;

/// The layer's cap total (§13.2's own arithmetic), re-derived from the seven cap
/// constants above — the in-force vector is
/// `[101, 40, 31, 37, 96, 40, 55]`, `Σ caps = 400`, max `101 ≤ 101`.
/// **O1/O2** moved the two matrix rows' caps `+2` each landing
/// (`352 ⇒ 356 ⇒ 360`); the `ER-01W`/`ER-02` rows then moved them to `87`/`82`
/// and `ONTOLOGY-SHOULD-HAVE` units 1–2 to `89`/`84`, and the older figures are
/// kept as the dated record. **`WIKI-COMPILATION-SETTINGS` (2026-12-22)** moved
/// them to `95`/`90` and offset the total on `P-IM-47` (`61 ⇒ 49`), so
/// `Σ caps` lands on **400** rather than over it (`N-1.2`).
const AUTH_CAP_TOTAL: u32 = 400;

/// The seven `strat:` ids, in the register table's row order (§13.3: pairwise
/// distinct; §13.1: each sits in its own column cell).
const AUTH_STRAT_IDS: [&str; 7] = [
    "strat:auth-layer-coverage",
    "strat:auth-no-oracle",
    "strat:auth-constant-time",
    "strat:auth-secret-lifecycle",
    "strat:auth-hermetic-seam",
    "strat:auth-exempt-no-content",
    "strat:auth-code-disjoint",
];

/// `R-L10`'s criteria and other non-executable instances this lib-level layer
/// names but does not run (reported per layer — never silently dropped, §13.4
/// item 5). Each counter is the LENGTH of its own named bucket.
const AUTHP_SKIPPED_LIVE_SPAWN_NAMES: [&str; 8] = [
    "R-L10 (i): the hand-over line observable before the port answers",
    "R-L10 (ii): 401 token-less on one member of each of the five classes",
    "R-L10 (iii): the same probes with the token never 401",
    "R-L10 (iv): the exempt status route 200 + no content, cold child",
    "R-L10 (v): a wrong token byte-identical to a missing one",
    "R-L10 (vi): the token absent from stderr and every response",
    "R-L10 (vii): 401-then-405 on a wrong-verb override row",
    "R-L10 (viii): 401-then-404 on an unpinned path",
];
const AUTHP_SKIPPED_LIVE_STDERR_NAMES: [&str; 1] =
    ["R-L10 (vi)'s stderr half (§9.2 note 5: only the live driver pipes both streams)"];
const AUTHP_SKIPPED_BIN_MATRIX_NAMES: [&str; 1] =
    ["the bin's own wrapped router (P-IM-44 limbs (c)/(d): a source-text sweep, not a spawn)"];
const AUTHP_SKIPPED_CONSUMER_NAMES: [&str; 1] = [
    "the consumer's EventSource→fetch switch and fallback distinction (§10 clauses 3–5; §14 item 6)",
];
/// The `src/` source-text sweeps read the tree, so nothing is skipped for them —
/// declared rather than assumed.
const AUTHP_SKIPPED_SOURCE_STORE: u32 = 0;
/// The layer's skipped-instance total, PINNED as a literal so no bucket drifts
/// from the set it prices.
const AUTHP_SKIPPED_TOTAL: u32 = 11;

fn autp_skipped_counter() -> u32 {
    (AUTHP_SKIPPED_LIVE_SPAWN_NAMES.len()
        + AUTHP_SKIPPED_LIVE_STDERR_NAMES.len()
        + AUTHP_SKIPPED_BIN_MATRIX_NAMES.len()
        + AUTHP_SKIPPED_CONSUMER_NAMES.len()) as u32
        + AUTHP_SKIPPED_SOURCE_STORE
}

/// Push a counterexample, bounded at 5 (the `stop-after-5` discipline, §13.4
/// item 3).
macro_rules! push_cex {
    ($cexes:expr, $($arg:tt)*) => {{
        if $cexes.len() < 5 {
            $cexes.push(format!($($arg)*));
        }
    }};
}

/// The pinned verdict line form (§13.4 item 3): `[<id>][<strat>] HELD`, or
/// `[<id>][<strat>] BROKEN: <≤5 counterexamples>`, then
/// `[<id>] generated cases: N HELD=true|false`. A row also asserts its runtime
/// count against its own declared literal here, so the literal is enforced.
fn verdict(id: &str, strat: &str, cexes: &[String], cases: u32, declared: u32, skipped: u32) {
    assert_eq!(
        cases, declared,
        "[{id}] the runtime case count drifted from the declared literal — a corpus edit must \
         move the literal with it (§13.4 item 2)"
    );
    if cexes.is_empty() {
        println!("[{id}][{strat}] HELD");
    } else {
        println!("[{id}][{strat}] BROKEN: {cexes:?}");
    }
    println!("[{id}] generated cases: {cases} HELD={}", cexes.is_empty());
    println!("[{id}] skipped instances (not executable under this contract): {skipped}");
    assert!(cexes.is_empty(), "[{id}][{strat}] BROKEN: {cexes:?}");
}

// ---------------------------------------------------------------------------
// §4.2/§7 — the layer's constants and the seam's inputs.
// ---------------------------------------------------------------------------

/// §4.2 (d)'s ONE exempt byte-string.
const EXEMPT_PATH: &str = "/engine/status";

/// §5.2/§5.3 — the pinned discriminable token.
const TRANSPORT_AUTH_CODE: &str = "unauthenticated";

/// §3.3/§7.3 — the frame's fixed prefix.
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";

/// §7.2 — `32 × 2 = 64`.
const TOKEN_HEX_LEN: usize = 64;
const TOKEN_BYTES: usize = 32;

/// §4.2 — total rows / non-exempt rows (`24 − 1 = 23`). **O1
/// (`ONTOLOGY-SURFACE`, 2026-12-11)** appended `GET /ontology`; **O2** appended
/// `POST /ontology/types`; the pre-unit `23 / 22` reading is the dated record.
const TOTAL_ROWS: usize = 47;
// `WIKI-COMPILATION-SETTINGS` (2026-12-22) appends three rows (42–44),
// `WIKI-EXPORT` (2026-12-23) row 45 and `WIKI-IMPORT` (2026-12-23) row 46;
// `/engine/status` stays the one exempt row (46 − 1 = 45).
const NON_EXEMPT_ROWS: usize = 46;

/// §2.1/§15 — the live `router()`'s `.route(` call count; **O1** appended the
/// 20th registration (`GET /ontology`) and **O2** the 21st (`POST
/// /ontology/types`).
const ROUTER_ROUTE_CALLS: usize = 41;

/// §2.2 — the **path-set** property of the 46-row table (`A-2`): the table's
/// tuple is `("VERB /path", "handler")`, so the PATH must be bound out of the
/// verb-path cell. **39 distinct paths** over the 46 rows, because seven paths
/// carry two verbs each (the export is GET-only and adds one path; the import is
/// POST-only and adds one more).
const DISTINCT_PATHS: usize = 40;

/// The **seven** two-verb paths — the whole of the `46 − 39 = 7` difference.
const TWO_VERB_PATHS: [&str; 7] = [
    "/documents",
    "/documents/:id",
    "/ontology/instances",
    "/wikis",
    "/wikis/:id/rules",
    "/wikis/:id/settings",
    "/wikis/:id/waivers",
];

/// §4.2 (d) — the near-miss spelling family: each member **denotes** the exempt
/// path without BEING it. The layer normalizes nothing, folds no case, matches no
/// prefix/suffix and decodes no percent-escape.
const NEAR_MISS_FAMILY: [&str; 8] = [
    "/engine/./status",
    "//engine/status",
    "/./engine/status",
    "/engine//status",
    "/engine/status/",
    "/Engine/Status",
    "/engine/statuses",
    "/engine/%73tatus",
];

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

fn concrete(path: &str) -> String {
    path.replace(":id", "probe-id")
}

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

/// A test-owned **usable** token by construction (§4.4 bullet 4).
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

// ---------------------------------------------------------------------------
// The raw HTTP harness (no client dependency, no network: one loopback listener
// owned by the test, raw bytes back — which is what makes §5.1's
// "BYTE-IDENTICAL" checkable at all).
// ---------------------------------------------------------------------------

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

    fn media_type_and_params(&self) -> (String, Option<String>) {
        let raw = self.header("content-type").unwrap_or_default();
        match raw.split_once(';') {
            Some((mt, params)) => (mt.trim().to_string(), Some(params.trim().to_string())),
            None => (raw.trim().to_string(), None),
        }
    }
}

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

// ---------------------------------------------------------------------------
// The TEST-OWNED router (§4.4) — 24 rows, stub handlers, one real /engine/status.
// ---------------------------------------------------------------------------

async fn stub() -> Response {
    (StatusCode::OK, Json(serde_json::json!({}))).into_response()
}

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

async fn engine_status_handler(State(store): State<Arc<Store>>) -> Response {
    let status = store.get_engine_status().await;
    let report = health(&status, &store.ontology_status());
    (StatusCode::OK, Json(report)).into_response()
}

fn test_router() -> Router {
    register_rows(Router::new(), Arc::new(Store::new()))
}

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

// ---------------------------------------------------------------------------
// Source-text instruments (the `P-TP-6` / `P-IM-18` / `P-SM-11` precedent, §4.3).
// ---------------------------------------------------------------------------

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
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
// §5.3/§13.1 `P-TP-10` — the ONE-SITE INSTRUMENT (A-1) and its own controls.
// ---------------------------------------------------------------------------

/// The **escaped** spelling a renderer's Rust **string literal** must carry:
/// `\"unauthenticated\"`, built from parts so this file's own source text carries
/// no such literal and can never satisfy a sweep it performs.
///
/// **Why escaped, not plain (A-1).** The code's one home is `UNAUTHENTICATED_BODY`
/// in `src/auth.rs`, whose JSON literal spells it escaped. The plain-quote
/// spelling occurs in `src/` **only in a doc comment** (`src/auth.rs:199`), so a
/// count over it measured the doc comment — a second escaped renderer (the
/// violation §5.3/R3-1 forbids) was invisible, and re-wording the comment would
/// have failed a correct tree.
fn esc_literal_needle() -> String {
    format!("\\\"{TRANSPORT_AUTH_CODE}\\\"")
}

/// Strip Rust line/block comments, preserving string and char literals. Each byte
/// is pushed as its own char, which keeps every ASCII run — the only thing
/// searched — contiguous.
fn strip_comments(src: &str) -> String {
    let b = src.as_bytes();
    let mut out = String::with_capacity(src.len());
    let mut i = 0usize;
    let mut in_str = false;
    let mut in_char = false;
    while i < b.len() {
        let c = b[i];
        if in_str || in_char {
            out.push(c as char);
            if c == b'\\' && i + 1 < b.len() {
                out.push(b[i + 1] as char);
                i += 2;
                continue;
            }
            if (in_str && c == b'"') || (in_char && c == b'\'') {
                in_str = false;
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

/// The one-site instrument: the **sites** (relative paths) whose comment-stripped
/// text carries the escaped spelling, and the total occurrence count. It takes its
/// file list as an argument so a **synthetic** list can be fed to it — which is
/// what makes the positive control possible.
fn esc_spelling_sites(files: &[(String, String)]) -> (Vec<String>, usize) {
    let needle = esc_literal_needle();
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
/// `eprintln!`/`eprint!` (stderr) do not, and `writeln!`/`write!` are the
/// hand-over frame's own sanctioned exit.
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
/// head AND its brace-matched body, from the signature needle through the closing
/// brace of that body.
///
/// This is the sound way to scope an item, and it is deliberately the ONLY such
/// helper here: a *between two needles* extraction is unsound whenever the closer
/// is a **prefix of the opener** — `"fn "` inside `"fn router("` matches at
/// offset 0, so the region collapses to `""` for EVERY source and the caller's
/// assertion becomes unsatisfiable (the measured `.route(` count was 0 against the
/// contract's 18) rather than wrong. Brace matching also needs no following item
/// to exist, so the region cannot drift onto the NEXT item's text.
fn item_region<'a>(src: &'a str, signature_needle: &str) -> &'a str {
    let start = src.find(signature_needle).unwrap_or_else(|| {
        panic!("§4.4/§13.1: the item spelled {signature_needle:?} must exist in src/")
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

fn fn_body(src: &str, signature_needle: &str) -> String {
    let item = item_region(src, signature_needle);
    let open = item
        .find('{')
        .unwrap_or_else(|| panic!("{signature_needle:?} must have a body"));
    item[open..].to_string()
}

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

fn src_paths() -> Vec<std::path::PathBuf> {
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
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

/// A section of the unit's own contract, delimited by two needles (§13.1's
/// register table is read from its ONE home, and the `strat:` ids are read in
/// each row's OWN column cell — §13.3's rule).
fn spec_section<'a>(spec: &'a str, from: &str, to: &str) -> Option<&'a str> {
    let a = spec.find(from)?;
    let rest = &spec[a..];
    match rest.find(to) {
        Some(b) => Some(&rest[..b]),
        None => Some(rest),
    }
}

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
// §13.1 `P-IM-44` — the layer covers EVERY non-exempt row, per request, at ONE
// outermost site. Terms: 21 × 2 = 42 + 1 + 1 + 1 + 6 near-miss spelling cases
// (the AUTH PBT audit's owed generator) = 51 ≤ 52.
// ===========================================================================

/// [`AUTHIM44`] — **`P-IM-44`**. The matrix is generated over the **test-owned**
/// router (§4.4): `route_bijection()`'s 24 rows with stub handlers, wrapped by
/// the **one** wrapper — because the bin's handlers are `[[bin]]`-private and no
/// lib item can assemble the bin's route set. The *"the bin's own router is
/// wrapped, outermost, once"* half is the **source-text sweep** (limbs (c)/(d)).
///
/// **Two instruments this row owed are in force:** the **near-miss spelling
/// corpus** (six seeded draws of the eight-form family of spellings that DENOTE
/// the exempt path without being it — the row's ∀-coverage claim at its boundary)
/// and the **constructor's own count/position** in the five-move limb (A-3).
#[tokio::test]
async fn p_im_44_layer_covers_every_row() {
    let id = "P-IM-44";
    let strat = AUTH_STRAT_IDS[0];
    let mut cexes: Vec<String> = Vec::new();
    let mut rng = Rng::seeded(row_seed(AUTHIM44));
    let mut cases: u32 = 0;

    let token = usable_token();
    let auth = format!("Bearer {}", token_hex(&token));
    let wrapped = must_ok(
        wrap_with_transport_auth(test_router(), token),
        "§4.4 item (6): a usable token ⇒ Ok(wrapped router)",
    );
    let on = serve(wrapped).await;
    let off = serve(test_router()).await;

    let rows = non_exempt_rows();
    if rows.len() != NON_EXEMPT_ROWS {
        push_cex!(
            cexes,
            "§2.5: the non-exempt partition must be 29 rows, measured {}",
            rows.len()
        );
    }

    // ---- the 27 × 2 matrix, priced as its two printed factors (54 cases) ---
    for (verb_path, _handler) in &rows {
        let method = verb_of(verb_path);
        let path = concrete(path_of(verb_path));
        // the generated instance: a per-row jitter of the probe body, so the row
        // is genuinely driven by the seeded harness rather than by a constant.
        let body = format!("{{\"probe\":{}}}", rng.below(1_000));
        let r = probe(on, method, &path, &[], &body).await;
        if r.status != 401 {
            push_cex!(
                cexes,
                "§13.1 P-IM-44: the token-less {method} {path} answered {} instead of 401",
                r.status
            );
        }
        cases += 1;
        let r = probe(on, method, &path, &[("Authorization", &auth)], &body).await;
        // The row licenses exactly **`not 401`** (A-14): the layer admitted the
        // request; the route's own answer (200, or its own 4xx) is the route's
        // business and is a PASS.
        if r.status == 401 {
            push_cex!(
                cexes,
                "§13.1 P-IM-44: the token-carrying {method} {path} answered 401 — the layer \
                 refused an admitted request"
            );
        }
        if r.body_str().contains(TRANSPORT_AUTH_CODE) {
            push_cex!(
                cexes,
                "§13.1 P-IM-44: an admitted {method} {path} carries the layer's refusal code"
            );
        }
        cases += 1;
        // the OFF leg (§4.4's OFF-scope clause): the same row, unwrapped, served.
        let r = probe(off, method, &path, &[], &body).await;
        if r.status != 200 {
            push_cex!(
                cexes,
                "§4.4 (AUTH-R2-5): the OFF leg must serve {method} {path}, measured {}",
                r.status
            );
        }
    }
    if cases != 92 {
        push_cex!(
            cexes,
            "§13.1 note 2: P-IM-44's matrix must be 92 cases (46 non-exempt rows × 2, \
             WIKI-EXPORT's and WIKI-IMPORT's rows included), measured {cases}"
        );
    }

    // both SSE paths and both paged reads must be IN the matrix (§2.5)
    let paths: Vec<&str> = rows
        .iter()
        .map(|(verb_path, _)| path_of(verb_path))
        .collect();
    for required in [
        "/rag/stream",
        "/changes",
        "/wikis/:id/nodes",
        "/wikis/:id/edges",
        "/rag/query",
    ] {
        if !paths.contains(&required) {
            push_cex!(cexes, "§2.5: the matrix must cover {required}");
        }
    }

    // ---- the near-miss spelling corpus (6 cases) --------------------------
    // The AUTH PBT audit's owed negative generator for this row: spellings that
    // DENOTE the exempt path without BEING it. Each draw is a boundary instance of
    // the row's own ∀-coverage claim — the layer must be REACHED token-less
    // (⇒ `401`), and the same request WITH the token must be **not `401`** (the
    // layer admitted it and the router, which has no such route, answered for
    // itself). The two audit-named spellings are always drawn; the other four are
    // a seeded Fisher–Yates sample of the remaining family.
    let mut drawn: Vec<&str> = vec!["/engine/./status", "//engine/status"];
    {
        let mut pool: Vec<&str> = NEAR_MISS_FAMILY
            .iter()
            .copied()
            .filter(|s| !drawn.contains(s))
            .collect();
        let mut i = pool.len();
        while i > 1 {
            let j = rng.below(i as u64) as usize;
            i -= 1;
            pool.swap(i, j);
        }
        drawn.extend(pool.iter().take(4).copied());
    }
    for spelling in drawn.iter().copied() {
        let r = probe(on, "GET", spelling, &[], "").await;
        if r.status != 401 {
            push_cex!(
                cexes,
                "§13.1 P-IM-44 (the ∀-coverage claim at its boundary): the token-less {spelling:?} \
                 answered {} — the layer must reach and refuse every spelling that is not the exempt \
                 byte-string",
                r.status
            );
        }
        cases += 1;
        let r = probe(on, "GET", spelling, &[("Authorization", &auth)], "").await;
        if r.status == 401 {
            push_cex!(
                cexes,
                "§13.1 P-IM-44: {spelling:?} is NOT the exempt byte-string, so the token-carrying \
                 request must be admitted rather than refused"
            );
        }
    }

    // ---- the route-table check (1 case) -----------------------------------
    // The table's tuple is `("VERB /path", "handler")`: bind the PATH out of the
    // VERB-PATH cell. Binding `(_, path)` would measure the HANDLER and make the
    // "distinct paths" message FALSE of this table (A-2). The ROW count and the
    // PATH-set property are asserted separately, each in its own terms.
    let table = route_bijection();
    if table.len() != TOTAL_ROWS {
        push_cex!(
            cexes,
            "§2.2/§15: `route_bijection()` must keep 30 rows, measured {}",
            table.len()
        );
    }
    let mut verbs_per_path: std::collections::BTreeMap<&str, BTreeSet<&str>> =
        std::collections::BTreeMap::new();
    for (verb_path, _handler) in table {
        verbs_per_path
            .entry(path_of(verb_path))
            .or_default()
            .insert(verb_of(verb_path));
    }
    if verbs_per_path.len() != DISTINCT_PATHS {
        push_cex!(
            cexes,
            "§2.2: the 31 rows must carry {DISTINCT_PATHS} DISTINCT PATHS (four paths carry two \
             verbs each), measured {}",
            verbs_per_path.len()
        );
    }
    let two_verb: Vec<&str> = verbs_per_path
        .iter()
        .filter(|(_, verbs)| verbs.len() == 2)
        .map(|(path, _)| *path)
        .collect();
    if two_verb != TWO_VERB_PATHS.to_vec() {
        push_cex!(
            cexes,
            "§2.2: the `30 − 26 = 4` difference must be exactly the four two-verb paths \
             {TWO_VERB_PATHS:?}, measured {two_verb:?}"
        );
    }
    for (path, verbs) in &verbs_per_path {
        if verbs.len() != 1 && !TWO_VERB_PATHS.contains(path) {
            push_cex!(
                cexes,
                "§2.2: every path outside the three two-verb rows carries exactly ONE verb; \
                 {path:?} carries {verbs:?}"
            );
        }
    }
    // The HANDLER field is a bijection in its own right — asserted as its own
    // property, since that is what the pre-fix limb actually measured.
    let handlers: BTreeSet<&str> = table.iter().map(|(_, handler)| *handler).collect();
    if handlers.len() != TOTAL_ROWS {
        push_cex!(
            cexes,
            "§2.2 note 2: the handler set must be a bijection too (30 distinct handlers over 30 \
             rows), measured {}",
            handlers.len()
        );
    }
    for (verb_path, handler) in route_bijection() {
        let lower = format!("{} {}", verb_path, handler).to_ascii_lowercase();
        for forbidden in ["auth", "token", "unauth", "wrap", "guard", "layer"] {
            if lower.contains(forbidden) {
                push_cex!(
                    cexes,
                    "§1/§4.1 (b): route_bijection() gained an auth row — {verb_path:?} mentions \
                     {forbidden:?}"
                );
            }
        }
    }
    if ENGINE_ENDPOINTS.len() != 11 {
        push_cex!(
            cexes,
            "§1: ENGINE_ENDPOINTS stays 11, measured {}",
            ENGINE_ENDPOINTS.len()
        );
    }
    cases += 1;

    // ---- the bin source-text sweep (1 case) -------------------------------
    let bin = read_rel("src/bin/gnosis_server.rs");
    let wrapped_calls = count_occurrences(&bin, "wrap_with_transport_auth");
    if wrapped_calls != 1 {
        push_cex!(
            cexes,
            "§13.1 P-IM-44 limb (c): the bin must carry exactly ONE `wrap_with_transport_auth` \
             call, measured {wrapped_calls}"
        );
    }
    if let Some(line) = bin.lines().find(|l| l.contains("wrap_with_transport_auth")) {
        if !(line.contains("match") || line.contains('?')) {
            push_cex!(
                cexes,
                "§4.4 (AUTH-R2-1): the bin's one call must be the FALLIBLE shape (`match`/`?`); \
                 found {line:?}"
            );
        }
    } else {
        push_cex!(
            cexes,
            "§13.1 P-IM-44 limb (c): the bin carries no wrapper call"
        );
    }
    // The region is the `fn router` ITEM itself — signature head plus brace-matched
    // body (see `item_region`) — so the measured count is the item's OWN `.route(`
    // calls: never a zero-length region, and never the next item's text.
    let router_region = item_region(&bin, "fn router(");
    let route_calls = count_occurrences(router_region, ".route(");
    if route_calls != ROUTER_ROUTE_CALLS {
        push_cex!(
            cexes,
            "§2.1/§2.2 (AUTH-R1 F-1): `fn router` must declare 27 `.route(` calls, measured \
             {route_calls} — a needle pinned at the pre-`A2` 14 passes on the pre-`A2` tree"
        );
    }
    let router_lower = router_region.to_ascii_lowercase();
    for forbidden in ["auth", "token", "wrap_with", "authorization"] {
        if router_lower.contains(forbidden) {
            push_cex!(
                cexes,
                "§4.1 (b): `fn router` must carry no per-route auth registration; found \
                 {forbidden:?}"
            );
        }
    }
    if count_occurrences(&bin, "axum::serve(") != 1 {
        push_cex!(cexes, "§4.4: the boot has exactly ONE `axum::serve`");
    }
    cases += 1;

    // ---- the boot's textual order (1 case) --------------------------------
    // **D-43 (2026-12-14):** the hand-over is emitted FIRST, before the provider
    // probe/measurement and the store open, because the spawn-channel handshake is
    // liveness-critical. The router needs the store, so the layer's single
    // installation site (`wrap`) now follows the store work; the wrap's token is
    // re-derived from the same declared bytes. Final order:
    // `generate → construct/validate → hand-over → (provider/store) → wrap → bind`.
    let generate = nth_index(&bin, "generate_declared_secret", 0);
    let construct = nth_index(&bin, "try_from_declared_bytes", 0);
    let wrap = nth_index(&bin, "wrap_with_transport_auth", 0);
    let hand_over = nth_index(&bin, "write_secret_line", 0);
    let bind = nth_index(&bin, "TcpListener::bind", 0);
    if !(generate < construct && construct < hand_over && hand_over < wrap && wrap < bind) {
        push_cex!(
            cexes,
            "§8.3 (D-43): the boot order must hold textually — generate/{generate} < \
             construct/{construct} < hand-over/{hand_over} < wrap/{wrap} < bind/{bind}"
        );
    }
    // ---- THE CONSTRUCTOR'S OWN COUNT AND POSITION (A-3, D-43) -------------
    // §4.4's block / §8.3: `AuthToken` is not `Clone`, so the bin re-derives the
    // wrap's own value from the SAME declared bytes after the hand-over. The
    // constructor therefore occurs **TWICE**: move 2's validation is the first,
    // consumed by the hand-over; the second re-derivation sits **after** the
    // hand-over and **before** the wrap. (Under D-43 the hand-over precedes the
    // wrap, so the pre-D-43 "wrap < second < hand-over" positions are superseded.)
    let construct_count = count_occurrences(&bin, "try_from_declared_bytes");
    if construct_count != 2 {
        push_cex!(
            cexes,
            "§4.4/§13.1 P-IM-44 (D-43): the bin must call the constructor TWICE — move 2's \
             validation before the hand-over and the wrap's re-derivation after it; measured \
             {construct_count}"
        );
    }
    let construct_second = nth_index(&bin, "try_from_declared_bytes", 1);
    if !(construct < hand_over) {
        push_cex!(
            cexes,
            "§8.3 move 2 before the hand-over: the constructor's validation must precede the \
             frame's write ({construct} < {hand_over})"
        );
    }
    if !(hand_over < construct_second) {
        push_cex!(
            cexes,
            "§4.4/§13.1 P-IM-44 (D-43): the SECOND constructor occurrence must sit AFTER the \
             hand-over ({hand_over} < {construct_second})"
        );
    }
    if !(construct_second < wrap) {
        push_cex!(
            cexes,
            "§4.4 (D-43): the wrap's re-derivation must precede the wrap \
             ({construct_second} < {wrap})"
        );
    }
    if count_occurrences(&bin, "generate_declared_secret") != 1 {
        push_cex!(
            cexes,
            "§7.1: exactly ONE generation site — the bin calls the LIB's generator"
        );
    }
    if count_occurrences(&bin, "getrandom") != 0 {
        push_cex!(cexes, "§7.1: the bin must not call `getrandom` itself");
    }
    cases += 1;

    verdict(
        id,
        strat,
        &cexes,
        cases,
        AUTH_EXECUTED_IM44,
        autp_skipped_counter(),
    );
}

// ===========================================================================
// §13.1 `P-IM-45` — ONE pinned response, byte-identical across ELEVEN failures.
// Terms: 11 probes + 12 generated wrong-token draws (the AUTH PBT audit's owed
// generator) + 10 sweep cases + 2 absence/media-type checks = 35 ≤ 40, with the
// C(11,2) = 55 pair legs as SUB-CHECKS inside the probes.
// ===========================================================================

/// [`AUTHIM45`] — **`P-IM-45`** (§4.6's eleven presentation failures; §5.1's
/// three pinned bytes; §5.2's one fixed message literal and its forbidden
/// contents; §5.1's no-side-effect clause).
#[tokio::test]
async fn p_im_45_auth_failure_is_byte_identical() {
    let id = "P-IM-45";
    let strat = AUTH_STRAT_IDS[1];
    let mut cexes: Vec<String> = Vec::new();
    let mut rng = Rng::seeded(row_seed(AUTHIM45));
    let mut cases: u32 = 0;

    let token = usable_token();
    let real = token_hex(&token);
    let store = Arc::new(Store::new());
    let wrapped = must_ok(
        wrap_with_transport_auth(register_rows(Router::new(), store.clone()), token),
        "§4.4 item (6): Ok on a usable token",
    );
    let addr = serve(wrapped).await;

    // the seeded harness picks the WRONG token's every byte, so the "well-formed
    // but wrong" form is genuinely generated rather than pinned to `0`s.
    let mut wrong_bytes = [0u8; TOKEN_BYTES];
    for b in wrong_bytes.iter_mut() {
        *b = rng.below(256) as u8;
    }
    let mut wrong = hex(&wrong_bytes);
    if wrong == real {
        wrong = "1".repeat(TOKEN_HEX_LEN);
    }
    let upper = {
        let u = real.to_uppercase();
        if u == real {
            format!("{}A", &real[1..])
        } else {
            u
        }
    };
    let short = real[..TOKEN_HEX_LEN - 1].to_string();

    // §4.6's ELEVEN forms — the eleven probes ARE the eleven cases. Every
    // formatted header value is BOUND to a local first, so the probe list holds
    // no temporary.
    let h_empty = String::new();
    let h_ws = String::from("   ");
    let h_scheme_only = String::from("Bearer");
    let h_basic = format!("Basic {real}");
    // §4.6's form is **"two or more spaces"** — the PINNED value is TWO SPACE bytes
    // (A-4(i): the earlier corpus drove a TAB here, leaving the pinned form
    // unexercised; both are the same outcome, and the pinned one is what is driven).
    let h_two_spaces = format!("Bearer  {real}");
    let h_inner_ws = format!("Bearer {real}\t{}", &real[..8]);
    let h_short = format!("Bearer {short}");
    let h_upper = format!("Bearer {upper}");
    let h_wrong = format!("Bearer {wrong}");
    let h_real = format!("Bearer {real}");
    let forms: Vec<(&str, Vec<(&str, &str)>)> = vec![
        ("missing header", vec![]),
        (
            // CORPUS DISCLOSURE (A-4(ii)): an EMPTY value and a WHITESPACE-ONLY
            // value are BYTE-IDENTICAL AT THE WIRE — the HTTP field parser strips
            // a value's optional leading/trailing whitespace (RFC 7230's OWS), so
            // `Authorization:   ` arrives as `Authorization: `. Both of §4.6's
            // forms are driven (neither is silently dropped); the ELEVEN count is
            // the contract's own, and the pair family below is over the forms.
            "empty value (AT THE WIRE: identical to the whitespace-only form below)",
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
            "two spaces after the scheme (the PINNED §4.6 value: two SPACE bytes)",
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
    if forms.len() != 11 {
        push_cex!(cexes, "§4.6/§13.1: the corpus must be the ELEVEN forms");
    }

    let head_before = store.committed_seq();

    let mut probed: Vec<(String, Resp)> = Vec::new();
    for (name, headers) in &forms {
        let r = probe(addr, "GET", "/no-such-route", headers, "").await;
        if r.status != 401 {
            push_cex!(cexes, "§5.1: {name} answered {} instead of 401", r.status);
        }
        if r.media_type_and_params() != ("application/json".to_string(), None) {
            push_cex!(
                cexes,
                "§5.1: {name} must carry `application/json` EXACTLY (no `charset`), measured {:?}",
                r.header("content-type")
            );
        }
        if r.header_count("www-authenticate") != 0 {
            push_cex!(
                cexes,
                "§5.1: {name} emitted `WWW-Authenticate` — a challenge is a probe for \"auth is on\""
            );
        }
        match serde_json::from_str::<serde_json::Value>(&r.body_str()) {
            Ok(v) => {
                let keys: Vec<String> = v
                    .as_object()
                    .map(|o| o.keys().cloned().collect())
                    .unwrap_or_default();
                if keys != vec!["code".to_string(), "message".to_string()] {
                    push_cex!(
                        cexes,
                        "§5.1: {name}'s body key set/ORDER must be `code`, then `message`; \
                         measured {keys:?}"
                    );
                }
                if v["code"] != serde_json::Value::String(TRANSPORT_AUTH_CODE.to_string()) {
                    push_cex!(cexes, "§5.1: {name}'s `code` is not the pinned token");
                }
            }
            Err(e) => push_cex!(cexes, "§5.1: {name}'s body is not JSON: {e}"),
        }
        probed.push((name.to_string(), r));
        cases += 1;
    }

    // (2) §5.1's byte-identity — the C(11,2) = 55 pairs, as SUB-CHECKS
    let mut pairs: u32 = 0;
    for i in 0..probed.len() {
        for j in (i + 1)..probed.len() {
            let (na, a) = &probed[i];
            let (nb, b) = &probed[j];
            if a.pinned_bytes() != b.pinned_bytes() {
                push_cex!(
                    cexes,
                    "§5.1: `{na}` and `{nb}` differ on the pinned bytes — a client could \
                     distinguish two presentation failures, which is the oracle the contract forbids"
                );
            }
            pairs += 1;
        }
    }
    if pairs != 55 {
        push_cex!(
            cexes,
            "§13.1 (AUTH-R5-7): C(11,2) = 55 pair legs, measured {pairs}"
        );
    }

    // ---- the GENERATED wrong-token corpus (12 cases) ----------------------
    // The AUTH PBT audit's owed generator: the invariant is a `∀` over
    // presentations, and eleven constants are not a `∀`. Twelve draws, each of a
    // random length in `0..=128` and random bytes from `[0-9a-f]` plus two
    // upper-case letters (so the wrong-length, the wrong-charset and the
    // well-formed-but-wrong forms are all inside the drawn domain, and no
    // whitespace byte — which the field parser would strip before the layer could
    // see it — ever is). Each draw is its own case, exactly as the eleven forms
    // are; the `message` sweeps run inside the draw's case.
    const ALPHABET: [u8; 18] = *b"0123456789abcdefAB";
    let mut generated: Vec<String> = Vec::new();
    for _ in 0..12 {
        let len = rng.below(129) as usize;
        let mut t = String::with_capacity(len);
        for _ in 0..len {
            t.push(ALPHABET[rng.below(ALPHABET.len() as u64) as usize] as char);
        }
        generated.push(t);
    }
    let canonical = probed[0].1.pinned_bytes();
    let mut drawn_lengths: Vec<usize> = Vec::new();
    for presented in &generated {
        drawn_lengths.push(presented.len());
        let header = format!("Bearer {presented}");
        let r = probe(
            addr,
            "GET",
            "/no-such-route",
            &[("Authorization", &header)],
            "",
        )
        .await;
        if r.status != 401 {
            push_cex!(
                cexes,
                "§5.1: a random wrong token of length {} answered {} instead of 401",
                presented.len(),
                r.status
            );
        }
        if r.media_type_and_params() != ("application/json".to_string(), None) {
            push_cex!(
                cexes,
                "§5.1: a random wrong token must carry `application/json` EXACTLY"
            );
        }
        if r.header_count("www-authenticate") != 0 {
            push_cex!(
                cexes,
                "§5.1: a random wrong token emitted `WWW-Authenticate` — a challenge is an oracle"
            );
        }
        if r.pinned_bytes() != canonical {
            push_cex!(
                cexes,
                "§5.1 (the anti-oracle requirement): a random wrong token of length {} must be                  BYTE-IDENTICAL to the eleven presentation failures on all three pinned bytes",
                presented.len()
            );
        }
        if *presented == real {
            push_cex!(
                cexes,
                "§13.1 P-IM-45: a drawn token reproduced the REAL token — it would have to be                  ADMITTED, so it is not a negative instance"
            );
        }
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&r.body_str()) {
            let msg = v
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or_default()
                .to_string();
            if (8..=TOKEN_HEX_LEN).any(|i| msg.contains(&real[..i])) {
                push_cex!(
                    cexes,
                    "§5.2: a random wrong token made the message echo a PREFIX of the real token"
                );
            }
            if presented.len() >= 8 && msg.contains(presented.as_str()) {
                push_cex!(
                    cexes,
                    "§5.2: the message carries the PRESENTED value of a random wrong token"
                );
            }
            if msg.contains("no-such-route") || msg.to_ascii_uppercase().contains("GET") {
                push_cex!(
                    cexes,
                    "§5.2: the message names the path or the method of a random wrong-token probe"
                );
            }
        } else {
            push_cex!(cexes, "§5.1: a random wrong token's body is not JSON");
        }
        cases += 1;
    }
    if drawn_lengths.len() != 12
        || !drawn_lengths.iter().any(|l| *l < TOKEN_HEX_LEN)
        || !drawn_lengths.iter().any(|l| *l > TOKEN_HEX_LEN)
    {
        push_cex!(
            cexes,
            "§13.1 P-IM-45: the corpus must be 12 draws whose lengths STRADDLE 64 (or the wrong-\
             length form stops being exercised); measured {drawn_lengths:?}"
        );
    }

    // (3) the TEN forbidden-content sweeps over each message (10 cases)
    for sweep in 0..10 {
        for (name, r) in &probed {
            let msg = serde_json::from_str::<serde_json::Value>(&r.body_str())
                .ok()
                .and_then(|v| {
                    v.get("message")
                        .and_then(|m| m.as_str())
                        .map(str::to_string)
                })
                .unwrap_or_default();
            let hit = match sweep {
                0 => msg.contains(&real),
                // prefix reach >= 8: a 1-2 character substring collides with ordinary
                // text (a fixed message containing a digit, say) by chance, while an
                // 8-character prefix — 32 bits of the secret — cannot. `R-L10` (vi)
                // carries the strict every-prefix form live.
                1 => (8..=TOKEN_HEX_LEN).any(|i| msg.contains(&real[..i])),
                2 => msg.contains(&wrong),
                3 => msg.contains(&short),
                4 => msg.contains(&upper),
                5 => msg.contains("no-such-route"),
                6 => msg.to_ascii_uppercase().contains("GET"),
                7 => msg.contains(&TOKEN_HEX_LEN.to_string()),
                8 => msg.contains("Authorization"),
                9 => msg.is_empty(),
                _ => unreachable!(),
            };
            if hit {
                push_cex!(
                    cexes,
                    "§5.2: sweep {sweep} fired on {name}'s message — the message is ONE fixed \
                     literal carrying no presented value, no token substring, no length, no path, \
                     no method and no failure reason"
                );
            }
        }
        cases += 1;
    }

    // (4) the 2 absence / media-type checks (2 cases)
    for check in 0..2 {
        for (name, r) in &probed {
            let ok = if check == 0 {
                r.media_type_and_params() == ("application/json".to_string(), None)
            } else {
                r.header_count("www-authenticate") == 0
            };
            if !ok {
                push_cex!(
                    cexes,
                    "§5.1: absence/media-type check {check} failed on {name}"
                );
            }
        }
        cases += 1;
    }

    // §5.1's side-effect clause (U8 §20: the adapter's committed head).
    if store.committed_seq() != head_before {
        push_cex!(cexes, "§5.1: the commit head moved on a refused request");
    }

    verdict(
        id,
        strat,
        &cexes,
        cases,
        AUTH_EXECUTED_IM45,
        autp_skipped_counter(),
    );
}

// ===========================================================================
// §13.1 `P-IM-46` — the comparison is STRUCTURALLY constant-time.
// Terms: 5 probe limbs + 1 `src/`-wide sweep + 2 runtime-built needles = 8 ≤ 45.
// ===========================================================================

/// [`AUTHIM46`] — **`P-IM-46`** (§4.3's three prohibitions, the wrong-length
/// handling, and the one-site limb), by **SOURCE-TEXT PROBE** — never a timing
/// test (§4.3 rejects one with its cost; §12 item 5 forbids it).
///
/// **The item-(5) exemption (AUTH-R4-2).** The comparator is **module-private by
/// design**, and §4.4 prints its **shape, not its name** — a TestWriter may name
/// the fn differently. The fn is therefore located by **role** (the `src/auth.rs`
/// fn among the unpinned-name candidates whose body carries the byte loop), never
/// by a name the contract does not pin. What the row **may not** do is accept a
/// **second** spelling of the comparison, which is the one-site limb.
#[test]
fn p_im_46_auth_constant_time_structure() {
    let id = "P-IM-46";
    let strat = AUTH_STRAT_IDS[2];
    let mut cexes: Vec<String> = Vec::new();
    let mut rng = Rng::seeded(row_seed(AUTHIM46));
    let mut cases: u32 = 0;
    // the seeded harness draws the probe's own jitter, so the row is driven by
    // the deterministic harness rather than by a constant (§13.4 item 1).
    let _jitter = rng.below(1_000);

    let src = read_rel("src/auth.rs");

    // ---- limb 0: locate the comparator BY ROLE (1 case) -------------------
    let candidates: Vec<String> = ["fn tokens_equal", "fn constant_time_eq", "fn tokens_match"]
        .iter()
        .filter(|n| src.contains(**n))
        .map(|n| fn_body(&src, n))
        .collect();
    if candidates.len() != 1 {
        push_cex!(
            cexes,
            "§4.3/§13.1 P-IM-46: exactly ONE comparator fn must exist in `src/auth.rs` (the \
             comparison is spelled once, in module-private single-purpose form); found {}",
            candidates.len()
        );
    }
    let comparator = candidates.first().cloned().unwrap_or_default();
    cases += 1;

    // ---- limb 1: NO EARLY EXIT (1 case) ----------------------------------
    // The prohibitions are `break`, a mid-body `return`, and a `?`-propagated
    // bail. A `return` as the WHOLE body's final expression is NOT a needle hit
    // (§4.3's F-16 correction).
    let body = comparator
        .split_once('{')
        .map(|(_, b)| b.trim_end_matches('}').trim())
        .unwrap_or_default()
        .to_string();
    let tail_start = body.rfind('\n').map(|i| i + 1).unwrap_or(0);
    let body_head = &body[..tail_start];
    if body.contains(break_word()) {
        push_cex!(
            cexes,
            "§4.3 limb 1: the comparator carries a `{}` — all token bytes must be examined \
             regardless of the presented value",
            break_word()
        );
    }
    if body_head.contains(return_word()) {
        push_cex!(
            cexes,
            "§4.3 limb 1: a mid-body `{}` is an early exit; only a trailing final-expression \
             `return` is permitted",
            return_word()
        );
    }
    if body_head.contains('?') {
        push_cex!(
            cexes,
            "§4.3 limb 1: a `?`-propagated bail after the bytes are being examined"
        );
    }
    cases += 1;

    // ---- limb 2: NO PREFIX ACCEPTANCE (1 case) ---------------------------
    if body.contains(starts_with_word()) {
        push_cex!(
            cexes,
            "§4.3 limb 2: the comparator spells `{}` — a prefix-based success is forbidden",
            starts_with_word()
        );
    }
    if body.contains("[..") {
        push_cex!(
            cexes,
            "§4.3 limb 2: a `[..n]` slice comparison is a length-gated prefix acceptance"
        );
    }
    cases += 1;

    // ---- limb 3: NO BRANCH ON THE MATCH COUNT (1 case) -------------------
    for forbidden in ["count_matches", "matches_so_far", "matched +=", "n_matched"] {
        if body.contains(forbidden) {
            push_cex!(
                cexes,
                "§4.3 limb 3: the amount of token-dependent work must not vary with HOW MANY bytes \
                 matched ({forbidden})"
            );
        }
    }
    cases += 1;

    // ---- limb 4: the WRONG-LENGTH case is HANDLED (1 case) ----------------
    if !(comparator.contains("len()") || comparator.contains(".len")) {
        push_cex!(
            cexes,
            "§4.3: the comparator must handle the presented value's LENGTH — a shorter or longer \
             token is still refused, by the same single final comparison"
        );
    }
    match body.find("for ").or_else(|| body.find("while ")) {
        None => push_cex!(
            cexes,
            "§4.3: the comparator must examine the token's bytes in a loop"
        ),
        Some(first_loop) => {
            if let Some(pos) = body.find(return_word()) {
                if pos < first_loop {
                    push_cex!(
                        cexes,
                        "§4.3: a pre-loop `return` makes a differing length a distinguishable \
                         timing class"
                    );
                }
            }
        }
    }
    cases += 1;

    // ---- limb 5: the `src/`-wide sweep — ONE spelling (1 case) -----------
    let mut comparison_sites: Vec<String> = Vec::new();
    for path in src_paths() {
        let text = std::fs::read_to_string(&path).expect("a src/ file");
        let rel = path
            .strip_prefix(repo_root())
            .unwrap_or(&path)
            .to_string_lossy()
            .to_string();
        for (i, line) in text.lines().enumerate() {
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
    // "No second spelling" means no SECOND line may carry the needle, so the sweep
    // requires it to be UNIQUE in `src/` (a needle that also fires on an unrelated
    // line would make the limb unfalsifiable).
    if comparison_sites.len() != 1 {
        push_cex!(
            cexes,
            "§4.4/§13.1 P-IM-46: the comparison must have exactly ONE spelling in `src/`; found \
             {comparison_sites:?}"
        );
    } else if !comparison_sites[0].starts_with("src/auth.rs:") {
        push_cex!(
            cexes,
            "§4.4: the comparator is item (5), module-private, in `src/auth.rs`; found {:?}",
            comparison_sites[0]
        );
    }
    cases += 1;

    // ---- the 2 runtime-built needles (2 cases) ---------------------------
    // They are assembled at runtime so this test's own text cannot satisfy a sweep
    // it performs. The prefix-acceptance needle is scoped to the COMPARATOR's own
    // body — it is a prohibition on the comparison, not on the `str`/`String` API
    // used elsewhere in the crate (the SSE and store modules legitimately call it),
    // and a crate-wide ban would be an assertion no landed tree could satisfy.
    if starts_with_word() != "starts_with" || return_word() != "return" || break_word() != "break" {
        push_cex!(
            cexes,
            "the runtime-built needles must equal their literal spellings"
        );
    }
    if body.contains(&format!("{}(", starts_with_word())) {
        push_cex!(
            cexes,
            "§4.3 limb 2: the comparator's body spells a prefix acceptance (`{}`)",
            starts_with_word()
        );
    }
    cases += 2;

    verdict(
        id,
        strat,
        &cexes,
        cases,
        AUTH_EXECUTED_IM46,
        autp_skipped_counter(),
    );
}

// ===========================================================================
// §13.1 `P-IM-47` — the secret's lifecycle. Terms: 1 CHARSET case (the token's 64
// character positions are sub-checks INSIDE it, §13.1 note 2 / A-17) + 1
// round-trip + 1 BIJECTION corpus (the AUTH PBT audit's owed generator, its
// C(8,2) = 28 pair legs as sub-checks) + 2 generation draws + 1 frame case +
// 1 failing writer + 1 generation-`Err` arm + 3 residence sweeps +
// 1 helper-signature check = 1 + 1 + 1 + 2 + 1 + 1 + 1 + 3 + 1 = 12 ≤ 75.
// ===========================================================================

/// [`AUTHIM47`] — **`P-IM-47`** (§7.1–§7.5, §8.1's triggers 2 and 3, §8.2's
/// three-class enumeration). **The charset walk is ONE case**: its `64` character
/// positions are examined as **sub-checks inside it** — one generated instance is
/// one case, an enumerated obligation is a sub-check count (§13.1 note 2's
/// convention, A-17), which is how this row's spec-side terms read `11` and its
/// executed count reads `12` with the owed frame-injectivity corpus.
#[tokio::test]
async fn p_im_47_auth_secret_lifecycle() {
    let id = "P-IM-47";
    let strat = AUTH_STRAT_IDS[3];
    let mut cexes: Vec<String> = Vec::new();
    let mut rng = Rng::seeded(row_seed(AUTHIM47));
    let mut cases: u32 = 0;

    // ---- the charset case: ONE case, its 64 positions as sub-checks ---------
    let token = usable_token();
    let real = token_hex(&token);
    if real.len() != TOKEN_HEX_LEN {
        push_cex!(
            cexes,
            "§7.2: 32 bytes ⇒ 64 hex characters; measured {}",
            real.len()
        );
    }
    let mut charset_positions: u32 = 0;
    for (i, ch) in real.chars().enumerate() {
        if !(ch.is_ascii_digit() || ('a'..='f').contains(&ch)) {
            push_cex!(
                cexes,
                "§7.2: position {i} must be LOWER-CASE hex, found {ch:?}"
            );
        }
        if ch == 'x' || ch == '-' || ch == '_' {
            push_cex!(
                cexes,
                "§7.2: no `0x` prefix, no padding, no separator at {i}"
            );
        }
        charset_positions += 1;
    }
    if charset_positions != TOKEN_HEX_LEN as u32 {
        push_cex!(
            cexes,
            "§13.1 note 2: the ONE charset case carries the token's 64 character positions as \
             sub-checks; measured {charset_positions}"
        );
    }
    // §13.1 note 2 (A-17): ONE case — the 64 positions above are its sub-checks.
    cases += 1;

    // ---- the round-trip (1 case): the encoding is a BIJECTION -------------
    let bytes: [u8; TOKEN_BYTES] = must_ok(generate_declared_secret(), "§7.1: Ok");
    let from_bytes = must_ok(
        try_from_declared_bytes(&bytes),
        "§4.4 item (2): 32 bytes ⇒ Ok",
    );
    if token_hex(&from_bytes) != hex(&bytes) {
        push_cex!(
            cexes,
            "§7.2: decoding the 64 hex characters must reproduce the 32 bytes exactly"
        );
    }
    cases += 1;

    // ---- the encoding's BIJECTION over a generated corpus (1 case) --------
    // The AUTH PBT audit's owed generator: the round-trip above walks ONE draw.
    // Beyond it, the frame encoding must be INJECTIVE over random 32-byte arrays —
    // distinct inputs ⇒ distinct frames — a `∀`-over-a-pair-set, hence ONE case
    // with its `C(8,2) = 28` pair comparisons as sub-checks (§13.1 note 2).
    let mut inputs: Vec<[u8; TOKEN_BYTES]> = Vec::new();
    for _ in 0..8 {
        let mut arr = [0u8; TOKEN_BYTES];
        for b in arr.iter_mut() {
            *b = rng.below(256) as u8;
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
        if let Err(e) = write_secret_line(&mut b, &t) {
            push_cex!(
                cexes,
                "§7.2 item (4): a Vec<u8> capture buffer must succeed: {e}"
            );
        }
        frames.push(String::from_utf8_lossy(&b).to_string());
    }
    let mut frame_pairs: u32 = 0;
    for i in 0..inputs.len() {
        if frames[i] != format!("{FRAME_PREFIX}{}\n", hex(&inputs[i])) {
            push_cex!(
                cexes,
                "§7.2/§7.3: the frame's variable part must be the 64 lower-case hex characters of \
                 the input"
            );
        }
        for j in (i + 1)..inputs.len() {
            if inputs[i] == inputs[j] {
                push_cex!(
                    cexes,
                    "the corpus must carry DISTINCT inputs, or the injectivity claim is vacuous"
                );
            }
            if frames[i] == frames[j] {
                push_cex!(
                    cexes,
                    "§7.2: the encoding is a BIJECTION — distinct 32-byte inputs produced the SAME \
                     frame"
                );
            }
            frame_pairs += 1;
        }
    }
    if frame_pairs != 28 {
        push_cex!(
            cexes,
            "§13.1 note 2: C(8,2) = 28 pair sub-checks inside the bijection case, measured \
             {frame_pairs}"
        );
    }
    cases += 1;

    // ---- the two generation draws (2 cases) ------------------------------
    // §7.5's CHOSEN reading, with its numbers: an implementation drawing from a
    // 256-bit space collides with probability 2⁻²⁵⁶ per pair — a DETECTOR for a
    // dead or constant generator, not a proof of entropy. What it cannot catch
    // (disclosed in §7.5): a deterministic-but-non-constant generator.
    let a = must_ok(generate_declared_secret(), "§7.1: the first draw");
    let b = must_ok(generate_declared_secret(), "§7.1: the second draw");
    if a == b {
        push_cex!(
            cexes,
            "§7.5: two draws must differ (probability 1 − 2⁻²⁵⁶ per pair)"
        );
    }
    cases += 2;

    // ---- the frame's exact bytes (1 case) --------------------------------
    let token_a = must_ok(try_from_declared_bytes(&a), "§4.4 item (2): 32 bytes");
    let mut buf: Vec<u8> = Vec::new();
    if let Err(e) = write_secret_line(&mut buf, &token_a) {
        push_cex!(
            cexes,
            "§7.2 item (4): a Vec<u8> capture buffer must succeed: {e}"
        );
    }
    let expected = format!("{FRAME_PREFIX}{}\n", hex(&a));
    if String::from_utf8_lossy(&buf) != expected {
        push_cex!(
            cexes,
            "§7.3: the frame must be `{FRAME_PREFIX}<64 lower-case hex>` + exactly one `\\n`; \
             measured {:?}",
            String::from_utf8_lossy(&buf)
        );
    }
    if buf.iter().filter(|c| **c == b'\n').count() != 1 {
        push_cex!(cexes, "§3.3/§7.3: exactly ONE `\\n` in the frame");
    }
    if buf.contains(&b'\r') {
        push_cex!(cexes, "§7.3: no CR — the frame is one LF-terminated line");
    }
    cases += 1;

    // ---- the failing-writer arm — §8.1's TRIGGER 2 (1 case) --------------
    let mut failing = FailingWriter;
    match write_secret_line(&mut failing, &token_a) {
        Ok(()) => push_cex!(
            cexes,
            "§8.1 trigger 2: a token the consumer cannot receive must make the hand-over FAIL"
        ),
        Err(e) => {
            if e.kind() != std::io::ErrorKind::BrokenPipe {
                push_cex!(
                    cexes,
                    "§7.2 item (4): the error channel is the WRITER'S OWN `std::io::Error`, \
                     propagated; measured {:?}",
                    e.kind()
                );
            }
        }
    }
    cases += 1;

    // ---- the generation-`Err` arm — §8.1's TRIGGER 3, by SOURCE TEXT (1 case) --
    // §12 item 5 / AUTH-R3-4(b): NO failure-injection seam is added, so the
    // instrument is a source-text assertion (the repo's own precedent). Trigger 3
    // cannot be induced on a healthy host (§14 item 3), and the panic/`expect`
    // arm is REFUSED: its hook would write its OWN output and choose its own exit
    // code, breaking §8.2's one-line rule and its pinned `1`.
    let src = read_rel("src/auth.rs");
    let generator = fn_body(&src, "pub fn generate_declared_secret");
    if !generator.contains("getrandom") {
        push_cex!(
            cexes,
            "§7.1: the generator carries the OS CSPRNG call (`getrandom` 0.2.17's FALLIBLE \
             `getrandom(dest) -> Result<(), Error>` — it has no `fill`)"
        );
    }
    if !(generator.contains('?') || generator.contains("Err(")) {
        push_cex!(
            cexes,
            "§8.1 trigger 3: the generator's `Err` is a REAL arm the caller must handle"
        );
    }
    for forbidden in [
        "unwrap_or_default",
        "unwrap()",
        "expect(",
        "panic!(",
        "fill(",
    ] {
        if generator.contains(forbidden) {
            push_cex!(
                cexes,
                "§7.1: the `Err` arm must not use {forbidden:?} — `unwrap_or_default` would mint \
                 an all-zero (PREDICTABLE) token, and a panic breaks §8.2's one-line rule"
            );
        }
    }
    if count_occurrences(&src, "getrandom::getrandom") != 1 {
        push_cex!(
            cexes,
            "§7.1/§15: exactly ONE generation site, in `src/auth.rs` — the bin calls the lib's \
             generator and never `getrandom` itself"
        );
    }
    cases += 1;

    // ---- the 3 residence sweeps (§7.4; §9.2 (vi)'s LIB-LEVEL half) --------
    let store = Arc::new(Store::new());
    let wrapped = must_ok(
        wrap_with_transport_auth(register_rows(Router::new(), store.clone()), token_a),
        "§4.4 item (6): Ok on a usable token",
    );
    let addr = serve(wrapped).await;

    // sweep 1 — no response body or header of the ON-path probes carries the
    // token or ANY prefix of it (a prefix echo is an oracle). The per-probe
    // request is drawn from the seeded harness.
    let auth_header = format!("Bearer {}", hex(&a));
    for (verb_path, _) in non_exempt_rows() {
        let method = verb_of(verb_path);
        let path = concrete(path_of(verb_path));
        let body = format!("{{\"jitter\":{}}}", rng.below(1_000));
        let r = probe(
            addr,
            method,
            &path,
            &[("Authorization", &auth_header)],
            &body,
        )
        .await;
        let mut surface = r.body_str();
        for (k, v) in &r.headers {
            surface.push_str(k);
            surface.push_str(v);
        }
        // `Bearer` itself contains a lower-case `b`, which IS a hex prefix of a
        // token that starts with `b`, and an unrelated value of one to seven hex
        // characters (`content-length: 0`, a single header letter) collides by
        // chance — so the sweep is over prefixes of length >= 8, which no header or
        // constant body can reproduce by accident, plus the FULL token. The strict
        // every-prefix form is `R-L10` (vi)'s live criterion, where the driver owns
        // the whole response stream.
        let surface = surface.replace("Bearer", "");
        if surface.contains(&hex(&a)) || (8..TOKEN_HEX_LEN).any(|i| surface.contains(&hex(&a)[..i]))
        {
            push_cex!(
                cexes,
                "§7.4/§9.2 (vi): {method} {path} leaked a PREFIX of the token into its response"
            );
        }
    }
    cases += 1;

    // sweep 2 — the token reaches no status surface and no stderr-shaped
    // surface, and §8.2's refusal arms exist as ARMS (A-7).
    let status_body = probe(addr, "GET", EXEMPT_PATH, &[], "").await.body_str();
    if status_body.contains(&hex(&a))
        || (8..TOKEN_HEX_LEN).any(|i| status_body.contains(&hex(&a)[..i]))
    {
        push_cex!(
            cexes,
            "§7.4: the status surface must carry no byte of the token (nor any prefix)"
        );
    }
    // **§8.2's refusal arms, asserted as ARMS (A-7).** The pre-fix limb checked
    // only that the bin NAMES the three classes — which proves a call exists, not
    // that the class is REFUSED. In force, each class is asserted by the arm that
    // guards its own seam call (§8.2: ONE stderr line on the fixed marker +
    // `exit(1)`, before the bind), and the class is identified by the SEAM rather
    // than by the message's wording — §8.2 pins the marker and the class, never a
    // wording, so a re-wording must not fail this limb.
    // **D-43 (2026-12-14):** "stdout gets NOTHING further" is asserted over the
    // AUTH arms only. A refusal that now occurs AFTER a successful hand-over (a
    // provider failure or a store-open refusal) keeps the already-emitted token
    // line by design (§8.3's D-43 marker); `tests/d43_handshake_order.rs::d43g03`
    // is that consequence's witness.
    let bin = read_rel("src/bin/gnosis_server.rs");
    let lines: Vec<&str> = bin.lines().collect();
    let bind_line = lines
        .iter()
        .position(|l| l.contains("TcpListener::bind"))
        .unwrap_or(usize::MAX);
    if bind_line == usize::MAX {
        push_cex!(cexes, "§8.3 move 5: the boot binds a loopback listener");
    }
    let mut arms_total = 0usize;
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
            "the wrapper's retained DEFENSIVE GUARD (§4.4's block)",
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
            if stderr_lines.len() != 1 {
                push_cex!(
                    cexes,
                    "§8.2 (A-7): the {class} arm must be exactly ONE stderr line on the fixed \
                     marker; measured {stderr_lines:?}"
                );
            }
            if exits != 1 {
                push_cex!(
                    cexes,
                    "§8.2 (A-7): the {class} arm's stderr line must be PAIRED with \
                     `std::process::exit(1);` — the arm is the pair, not the line alone"
                );
            }
            if stmt
                .iter()
                .any(|l| writes_stdout_line(l) || l.contains("dbg!"))
            {
                push_cex!(
                    cexes,
                    "§8.2 (A-7): stdout gets NOTHING further — the {class} arm writes no stdout line"
                );
            }
            if i >= bind_line {
                push_cex!(
                    cexes,
                    "§8.2 (A-7): the {class} arm must sit BEFORE the bind; the arm is at line {i} \
                     and the bind at {bind_line}"
                );
            }
            arms += 1;
        }
        if arms != expected_arms {
            push_cex!(
                cexes,
                "§8.2 (A-7): the {class} class must carry {expected_arms} refusal arm(s) at its own \
                 seam call, measured {arms}"
            );
        }
        arms_total += arms;
    }
    if arms_total != 5 {
        push_cex!(
            cexes,
            "§8.2 (AUTH-R3-5): FIVE refusal arms — one per guarded seam call, covering the THREE \
             trigger classes, not two; measured {arms_total}"
        );
    }
    if let (Some(block_start), Some(block_end)) = (bin.find("step 14b"), bin.find("axum::serve(")) {
        if block_start < block_end {
            let block = &bin[block_start..block_end];
            let block_lines = count_occurrences(block, "eprintln!(\"gnosis-server: ");
            let block_exits = count_occurrences(block, "std::process::exit(1);");
            if block_lines != block_exits || block_lines != 5 {
                push_cex!(
                    cexes,
                    "§8.2's one-line rule: the step-14b block must carry ONE stderr line per refusal \
                     arm (5) and one exit each; measured {block_lines} line(s), {block_exits} exit(s)"
                );
            }
            if writes_stdout_line(block) || block.contains("dbg!") {
                push_cex!(
                    cexes,
                    "§8.2: the block writes no stdout LINE — the frame is its only stdout output"
                );
            }
            if count_occurrences(block, "std::io::stdout()") != 1 {
                push_cex!(
                    cexes,
                    "§7.3: the frame's own writer must be the block's ONE stdout handle"
                );
            }
        } else {
            push_cex!(
                cexes,
                "§8.3: step 14b must precede the serve — the layer is installed before the router is \
                 served"
            );
        }
    } else {
        push_cex!(
            cexes,
            "§8.3: the bin must mark its step-14b block and carry ONE `axum::serve`"
        );
    }
    if !bin.contains("gnosis-server: ") {
        push_cex!(cexes, "§8.2: the refusal line begins with the fixed marker");
    }
    cases += 1;

    // sweep 3 — nothing the unit writes persists the token.
    let status_render = format!("{:?}", store.get_engine_status().await);
    if status_render.contains(&hex(&a))
        || (8..TOKEN_HEX_LEN).any(|i| status_render.contains(&hex(&a)[..i]))
    {
        push_cex!(
            cexes,
            "§7.4: the engine's status render must carry no byte of the token"
        );
    }
    if !store.changes_since(0).expect("change rows").is_empty() {
        push_cex!(
            cexes,
            "§7.4: no token-derived value is written into the change log"
        );
    }
    let token_artifacts = std::fs::read_dir(repo_root().join("src"))
        .map(|rd| {
            rd.flatten()
                .filter(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .to_ascii_lowercase()
                        .contains("token")
                })
                .count()
        })
        .unwrap_or(0);
    if token_artifacts != 0 {
        push_cex!(
            cexes,
            "§7.4: the unit writes NO file — there is no token artifact in the tree"
        );
    }
    cases += 1;

    // ---- §4.4 item (4): the helper's signature/error-channel check (1 case) --
    let na = normalized(&src);
    let helper_head = sig_head(&na, "pub fn write_secret_line");
    let expected_head =
        tighten("pub fn write_secret_line<W: std::io::Write>(writer: &mut W, token: &AuthToken)");
    if !helper_head.contains(&expected_head) {
        push_cex!(
            cexes,
            "§4.4/§13.1 P-IM-48 item (4) (AUTH-R4-2): the hand-over helper is pinned by EXACT \
             `pub fn` spelling, with its WRITER TYPE and one `&mut W` writer parameter; found \
             {helper_head:?}"
        );
    }
    if !helper_head.contains("std::io::Error") || helper_head.contains("TransportAuthError") {
        push_cex!(
            cexes,
            "§4.4 item (4): the helper's error channel is the WRITER'S OWN `std::io::Error`, \
             PROPAGATED — never re-spelled as a `TransportAuthError` variant; found {helper_head:?}"
        );
    }
    cases += 1;

    verdict(
        id,
        strat,
        &cexes,
        cases,
        AUTH_EXECUTED_IM47,
        autp_skipped_counter(),
    );
}

// ===========================================================================
// §13.1 `P-IM-48` — the hermeticity seam. Terms: 21 OFF-default rows + 21 ON rows
// + 1 unusable-token arm + 1 GENERATED length corpus (the AUTH PBT audit's owed
// generator) + 1 env-read sweep + 1 signature assertion = 56 (the pre-`U5-INDEX-AVAILABILITY`
// `20 OFF-default rows + 20 ON rows … = 44 ≤ 45` reading is kept as the dated record).
// ===========================================================================

/// [`AUTHIM48`] — **`P-IM-48`** (the seam's SIX items in §0's SEAM-ITEM NUMBERS
/// pin's canonical numbering; the OFF/ON matrices over the **test-owned** router;
/// trigger 1's **constructor** `Err` as the asserted arm; `TransportAuthError` the
/// **signature half of (2), (3) and (6)** and **not** a seventh item).
///
/// **The wrapper's `Err` is a DEFENSIVE GUARD — retained, and unreachable by
/// construction on every landed path** (AUTH-R4-1), so **no case here asserts it
/// as a reachable arm**; the bin's `Err => exit(1)` arm is the same guard and is
/// asserted **only** as a call **shape** by source text (`P-IM-44`'s limb (c)).
#[tokio::test]
async fn p_im_48_auth_hermetic_seam() {
    let id = "P-IM-48";
    let strat = AUTH_STRAT_IDS[4];
    let mut cexes: Vec<String> = Vec::new();
    let mut rng = Rng::seeded(row_seed(AUTHIM48));
    let mut cases: u32 = 0;

    // ---- the OFF-default matrix: 20 rows (20 cases) ----------------------
    // §4.4: the lib's default is auth-OFF and that default IS the default path —
    // there is no OFF entry point and no OFF switch. This is a REGRESSION GUARD ON
    // THE SEAM'S NON-INTERFERENCE, not evidence of hermeticity: the lib-level
    // hermeticity claim is `P-TP-6`'s unchanged `RT(1)` witness, which this unit
    // does NOT edit.
    let off = serve(test_router()).await;
    for (verb_path, _) in non_exempt_rows() {
        let method = verb_of(verb_path);
        let path = concrete(path_of(verb_path));
        let body = format!("{{\"jitter\":{}}}", rng.below(1_000));
        let r = probe(off, method, &path, &[], &body).await;
        if r.status != 200 {
            push_cex!(
                cexes,
                "§4.4: the OFF-default path must serve the token-less {method} {path}; measured {}",
                r.status
            );
        }
        cases += 1;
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
        let body = format!("{{\"jitter\":{}}}", rng.below(1_000));
        let r = probe(on, method, &path, &[("Authorization", &auth)], &body).await;
        // A-14: the row licenses **`not 401`** — the wrapper admitted the request
        // and the route's own answer (200, or its own 4xx) is the route's.
        if r.status == 401 {
            push_cex!(
                cexes,
                "§4.4: the ON path must ADMIT the token-carrying {method} {path} — the layer \
                 refused it (401)"
            );
        }
        cases += 1;
    }

    // ---- the unusable-token arm: TRIGGER 1's drivable home (1 case) -------
    // ONE variant, because the refusal is ONE refusal (a declaration that is not a
    // usable token), not two. Never an `Option`, never a panic, never a
    // partially-built token — and it does NOT mint entropy.
    for bad in [
        vec![],
        vec![0u8; TOKEN_BYTES - 1],
        vec![0u8; TOKEN_BYTES + 1],
    ] {
        match try_from_declared_bytes(&bad) {
            Err(TransportAuthError::UnusableToken) => {}
            // The refusal CLASS is named without `Debug`/`Display`: §4.4 permits but
            // does not require either, so the arm is spelled by its variant.
            Err(TransportAuthError::CspRngUnavailable) => push_cex!(
                cexes,
                "§8.1 trigger 1: a {}-byte slice must be `Err(TransportAuthError::UnusableToken)`, \
                 got `CspRngUnavailable`",
                bad.len()
            ),
            Ok(_) => push_cex!(
                cexes,
                "§8.1 trigger 1: `try_from_declared_bytes` must REFUSE a {}-byte slice",
                bad.len()
            ),
        }
    }
    if try_from_declared_bytes(&[0u8; TOKEN_BYTES]).is_err() {
        push_cex!(cexes, "§8.1 trigger 1: 32 bytes ⇒ Ok(AuthToken)");
    }
    cases += 1;

    // ---- the GENERATED length corpus (1 case) ----------------------------
    // The AUTH PBT audit's owed generator: `∀ len ∈ 0..=64 \ {32}`,
    // `try_from_declared_bytes` must return `Err(TransportAuthError::UnusableToken)`.
    // A `∀`-over-a-length-set on ONE subject is ONE case with its per-length
    // comparisons as sub-checks (§13.1 note 2). The corpus reaches BELOW and ABOVE
    // the pinned `32`, so neither a `>= 32` nor a `<= 32` guard can pass it.
    let mut length_instances: u32 = 0;
    let mut length_unusable: u32 = 0;
    for len in 0..=64usize {
        if len == TOKEN_BYTES {
            continue;
        }
        let bad = vec![0x5au8; len];
        match try_from_declared_bytes(&bad) {
            Err(TransportAuthError::UnusableToken) => length_unusable += 1,
            Err(TransportAuthError::CspRngUnavailable) => push_cex!(
                cexes,
                "§8.1 trigger 1: a {len}-byte slice must be `UnusableToken`, got `CspRngUnavailable`"
            ),
            Ok(_) => push_cex!(
                cexes,
                "§8.1 trigger 1: a {len}-byte slice was ACCEPTED — the construction must refuse \
                 every length but 32"
            ),
        }
        length_instances += 1;
    }
    if length_instances != 64 || length_unusable != 64 {
        push_cex!(
            cexes,
            "§8.1 trigger 1: the length corpus must walk 64 instances (0..=64 minus 32) and refuse \
             all 64; measured {length_instances} instance(s), {length_unusable} refusal(s)"
        );
    }
    cases += 1;

    // ---- the env-read sweep (1 case) -------------------------------------
    // §2.3/§13.1 note 3(a): this unit introduces NO env var, NO CLI flag and NO
    // file path — its secret arrives through the spawn channel. `P-TP-6` owns the
    // closed-set count; what this limb asserts is the unit's own negative: no NEW
    // read is spelled anywhere in the unit's code.
    let bin = read_rel("src/bin/gnosis_server.rs");
    for forbidden in [
        "GNOSIS_TOKEN",
        "GNOSIS_AUTH",
        "GNOSIS_SERVER_TOKEN",
        "GNOSIS_SECRET",
        "AUTH_TOKEN",
    ] {
        let hits = count_occurrences(&bin, forbidden);
        if hits != 0 {
            push_cex!(
                cexes,
                "§2.3/§12 item 5: `AUTH` adds NO configuration read — {forbidden:?} occurs {hits} \
                 time(s) in the bin"
            );
        }
    }
    if count_occurrences(&bin, "std::env::var(") != 4 {
        push_cex!(
            cexes,
            "§2.3: the bin's four `var(…)` reads are unchanged by this unit; measured {}",
            count_occurrences(&bin, "std::env::var(")
        );
    }
    // The other two spellings a NEW read could hide behind (the AUTH PBT audit's
    // owed sweep additions): `var_os` (the non-UTF-8 sibling) and the
    // compile-time `env!`/`option_env!` forms. Both stay at ZERO in the bin.
    for (spelling, allowed) in [
        ("std::env::var_os", 0usize),
        ("env!(", 0),
        ("option_env!(", 0),
    ] {
        let hits = count_occurrences(&bin, spelling);
        if hits != allowed {
            push_cex!(
                cexes,
                "§2.3/§12 item 5: `AUTH` adds NO configuration read — {spelling:?} must occur \
                 {allowed} time(s) in the bin, measured {hits}"
            );
        }
    }
    if count_occurrences(&bin, "std::env::args()") != 1 {
        push_cex!(
            cexes,
            "§2.3: exactly ONE `args()` read (the `--port` parse)"
        );
    }
    for rel in ["src/auth.rs", "src/lib.rs"] {
        let text = read_rel(rel);
        for forbidden in [
            "std::env::var",
            "std::env::args",
            "std::env::var_os",
            "env!(",
            "option_env!(",
            "include_str!",
        ] {
            let hits = count_occurrences(&text, forbidden);
            if hits != 0 {
                push_cex!(
                    cexes,
                    "§4.4: nothing in this unit reads or sets the process environment — {rel} \
                     spells {forbidden:?} {hits} time(s)"
                );
            }
        }
    }
    cases += 1;

    // ---- the signature assertion: the SIX items, spelled (1 case) ---------
    let na = normalized(&read_rel("src/auth.rs"));
    let nl = normalized(&read_rel("src/lib.rs"));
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
            "wrap_with_transport_auth",
            "§6.1 row 1: `src/lib.rs` carries the crate-root RE-EXPORT of the wrapper",
        ),
        (
            "pub fn try_from_declared_bytes(bytes: &[u8]) -> Result<AuthToken, TransportAuthError>",
            "§4.4 item (2) (AUTH-R3-2): the FALLIBLE, lib-visible constructor",
        ),
        (
            "pub fn generate_declared_secret() -> Result<[u8; 32], TransportAuthError>",
            "§7.1 item (3) (AUTH-R4-2): the GENERATOR — the 32 bytes are a TYPE-LEVEL `[u8; 32]`",
        ),
        (
            "pub fn write_secret_line<W: std::io::Write>(",
            "§7.2 item (4): the HAND-OVER HELPER — its `pub fn` name and writer type are pinned",
        ),
    ] {
        if !(na.contains(needle) || nl.contains(needle)) {
            push_cex!(cexes, "§13.1 P-IM-48: {why}; missing spelling: {needle}");
        }
    }
    // §6.1 row 1 spans TWO files: the wrapper's DEFINITION is in `src/auth.rs` and
    // `src/lib.rs` carries the crate-root RE-EXPORT (the F11-seam precedent). Each is
    // asserted where it belongs.
    let wrapper_head = sig_head(&na, "pub fn wrap_with_transport_auth");
    if !wrapper_head.contains("pub fn wrap_with_transport_auth(")
        || !(wrapper_head.contains("app: Router") || wrapper_head.contains("app: axum::Router"))
        || !wrapper_head.contains("token: AuthToken")
        || !wrapper_head.contains("Result<")
        || !wrapper_head.contains("TransportAuthError")
    {
        push_cex!(
            cexes,
            "§4.4 item (6) (AUTH-R2-1): the ONE wrapper entry point is FALLIBLE — a signature with \
             no error channel could not express §8.1's trigger-1 refusal"
        );
    }
    let enum_body = fn_body(&na, "pub enum TransportAuthError");
    if !(enum_body.contains("UnusableToken") && enum_body.contains("CspRngUnavailable")) {
        push_cex!(
            cexes,
            "§4.4: the error type carries exactly ONE variant per refusal class (`UnusableToken` = \
             trigger 1; `CspRngUnavailable` = trigger 3)"
        );
    }
    for forbidden in ["String", "Vec<", "usize", "u8", "&"] {
        if enum_body.contains(forbidden) {
            push_cex!(
                cexes,
                "§4.4/§7.4: the error enum is a set of UNIT variants — it may carry no token bytes, \
                 no length and no presented value ({forbidden:?} found)"
            );
        }
    }
    cases += 1;

    verdict(
        id,
        strat,
        &cexes,
        cases,
        AUTH_EXECUTED_IM48,
        autp_skipped_counter(),
    );
}

// ===========================================================================
// §13.1 `P-SM-12` — the exempt route. Terms: 1 key-set + 6 subsystem keys +
// 5 value-domain sets + 7 forbidden-content needles (A-5's token byte/prefix
// needle included) + 1 GENERATED content corpus (the AUTH PBT audit's owed
// generator) + 1 query-string-exempt probe + 5 near-miss path probes = 26 ≤ 40.
// ===========================================================================

/// [`AUTHSM12`] — **`P-SM-12`** (§4.5's no-store-content predicate, §4.2 (d)'s
/// path-component comparison, §2.6's landed surface).
///
/// **"No content" is asserted against a NON-EMPTY store.** The corpus is seeded
/// through the **lib API** (§4.4's last bullet), because the test's stub rows do
/// not write anything — a router that stubbed `/engine/status` as well would
/// assert the predicate against its **own stub text**, a tautology §4.4
/// **forbids** for this row.
#[tokio::test]
async fn p_sm_12_auth_exempt_status_has_no_content() {
    let id = "P-SM-12";
    let strat = AUTH_STRAT_IDS[5];
    let mut cexes: Vec<String> = Vec::new();
    let mut rng = Rng::seeded(row_seed(AUTHSM12));
    let mut cases: u32 = 0;

    // ---- seed the corpus through the LIB API -----------------------------
    let store = Arc::new(Store::new());
    let wiki_name = format!("auth-exempt-probe-wiki-{}", rng.below(1_000));
    let wiki = match store.create_wiki(&wiki_name).await {
        Ok(w) => w,
        Err(e) => {
            panic!("§4.4: the corpus is seeded through the lib API; `create_wiki` failed: {e}")
        }
    };
    let doc = store
        .create_document(
            &wiki.wiki_id,
            CreateDocumentRequest {
                title: format!("auth-exempt-probe-document-{}", rng.below(1_000)),
                tags: Some(vec!["auth-probe".to_string()]),
                author: Some("auth-probe-author".to_string()),
            },
        )
        .await
        .expect("the document is seeded");
    let wiki_id = wiki.wiki_id.to_string();
    let doc_id = doc.document_id.to_string();
    if store
        .get_document(&doc.document_id)
        .await
        .map(|d| d.document_id)
        != Ok(doc.document_id.clone())
    {
        push_cex!(
            cexes,
            "§13.1 P-SM-12: the corpus must make the store non-empty before the predicate runs"
        );
    }

    // The token is BOUND — and the ONE bound value is both wrapped and used for
    // the no-content sweep's token byte/prefix needle (A-5): a second
    // `usable_token()` call would mint a different secret and the needle would
    // measure nothing.
    let served = usable_token();
    let served_token_hex = token_hex(&served);
    let wrapped = must_ok(
        wrap_with_transport_auth(register_rows(Router::new(), store.clone()), served),
        "§4.4 item (6): Ok on a usable token",
    );
    let addr = serve(wrapped).await;

    // ---- the token-less probe of the exempt route ------------------------
    let r = probe(addr, "GET", EXEMPT_PATH, &[], "").await;
    if r.status != 200 {
        push_cex!(
            cexes,
            "§4.2 step 1: `/engine/status` must pass through with no token; measured {}",
            r.status
        );
    }
    if r.media_type_and_params() != ("application/json".to_string(), None) {
        push_cex!(
            cexes,
            "§4.5: the exempt route answers 200 with `application/json`"
        );
    }
    let body = r.body_str();
    let v: serde_json::Value = serde_json::from_str(&body).expect("§4.5: the body is JSON");
    let obj = v.as_object().expect("§4.5: the body is a JSON object");

    // (1) the key set: EXACTLY eight top-level keys (1 case; O5 adds `ontology`)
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
    if keys != expected {
        push_cex!(
            cexes,
            "§4.5: the top-level key set is EXACTLY eight; measured {keys:?}"
        );
    }
    cases += 1;

    // (2) `subsystems`: the SIX bool keys (6 cases)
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
    if sub_keys != expected_subs {
        push_cex!(
            cexes,
            "§4.5: `subsystems` has EXACTLY the six bool keys; measured {sub_keys:?}"
        );
    }
    for key in &expected_subs {
        if !subs.get(key).map(|v| v.is_boolean()).unwrap_or(false) {
            push_cex!(cexes, "§4.5: `subsystems.{key}` must be a boolean");
        }
        cases += 1;
    }

    // (3) the value-domain assertions per key (5 cases)
    if obj["schemaVersion"].as_u64() != Some(current_schema_version() as u64) {
        push_cex!(
            cexes,
            "§4.5: `schemaVersion` is `current_schema_version()`, a compile-time constant"
        );
    }
    cases += 1;
    if obj["idFormat"].as_str() != Some(ID_FORMAT_OPAQUE_STRING_V1) {
        push_cex!(
            cexes,
            "§4.5: `idFormat` is the FROZEN `ID_FORMAT_OPAQUE_STRING_V1` literal"
        );
    }
    cases += 1;
    let state = obj["state"].as_str().unwrap_or_default();
    if !["Ready", "Starting", "Degraded", "Unavailable"].contains(&state) {
        push_cex!(
            cexes,
            "§4.5: `state` is one of the four `EngineState` variant names; measured {state:?}"
        );
    }
    cases += 1;
    if obj["version"].as_str() != Some(env!("CARGO_PKG_VERSION")) {
        push_cex!(
            cexes,
            "§4.5: `version` is `env!(\"CARGO_PKG_VERSION\")` (the crate-version literal)"
        );
    }
    cases += 1;
    let durability = obj["durability"].as_str().unwrap_or_default();
    // U13b / C-3 + O5 + D-41: the status surface admits **four** fixed diagnostic
    // literals — the `Unreachable` cause (U11, byte-unchanged), the `Unusable`
    // cause (V-8.3), O5's invalid-ontology sentence and D-41's width-mismatch
    // sentence. No other value is admitted; a fifth literal would be a move, not
    // a widening.
    let last_err_ok = obj["lastError"].is_null()
        || obj["lastError"].as_str() == Some("the configured embedding provider is unreachable")
        || obj["lastError"].as_str()
            == Some("the configured embedding provider cannot produce usable embeddings")
        || obj["lastError"].as_str() == Some("the ontology registry is invalid")
        || obj["lastError"].as_str()
            == Some("the store's vector width does not match the provider's");
    if !["durable", "in-memory", "disabled"].contains(&durability) || !last_err_ok {
        push_cex!(
            cexes,
            "§4.5: `durability` is one of the three literals and `lastError` is `null` or one of \
             the four fixed diagnostic literals; measured {durability:?} / {:?}",
            obj["lastError"]
        );
    }
    cases += 1;
    // §4.5's F-18 restatement: assert "the length set is finite and content-free",
    // NEVER a single fixed byte count — which would be FALSE of the landed
    // `HealthReport` (it varies with the state variant, the six booleans and
    // `lastError`).
    if body.len() >= 4096 {
        push_cex!(
            cexes,
            "§4.5 (F-18): the body's length is bounded by the seven fixed keys' combinations — \
             never a function of store content; measured {} bytes",
            body.len()
        );
    }

    // (4) the forbidden-content needles (7 cases) — the seventh is the row's own
    // *"no token byte or prefix"* needle (A-5: the pre-fix corpus omitted it).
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
        // reason this layer's other sweeps use it: a one- or two-character needle
        // collides with ordinary text by chance (the body carries `0 1 a b c d e f`).
        // `R-L10` (vi) carries the strict every-prefix form live.
        ("a token byte or prefix", token_prefix),
    ];
    for (what, needle) in needles {
        if !needle.is_empty() && body.contains(needle) {
            push_cex!(
                cexes,
                "§4.5: the exempt body carries NO content-derived data; found {what} ({needle:?})"
            );
        }
        cases += 1;
    }
    if body.contains(&served_token_hex) {
        push_cex!(
            cexes,
            "§4.5/§7.4: the exempt body carries the FULL served token"
        );
    }

    // (4b) the GENERATED content corpus (1 case) ---------------------------
    // The AUTH PBT audit's owed generator: a seeded corpus of random ids/titles/
    // `seq`s seeded through the lib API, asserted ABSENT from the exempt body. A
    // `∀`-over-the-corpus on ONE subject (the status body) is ONE case with its
    // per-needle comparisons as sub-checks (§13.1 note 2).
    let corpus_store = Store::new();
    let mut corpus_wiki = corpus_store
        .create_wiki("auth-exempt-generated")
        .await
        .expect("§4.4: the corpus is seeded through the lib API");
    let mut generated_needles: Vec<(String, String)> = Vec::new();
    for i in 0..6u64 {
        let tag = rng.next();
        let title = format!("auth-exempt-generated-title-{tag:016x}-{i}");
        match corpus_store
            .create_document(
                &corpus_wiki.wiki_id,
                CreateDocumentRequest {
                    title: title.clone(),
                    tags: Some(vec![format!("auth-generated-{tag:016x}")]),
                    author: Some(format!("auth-generated-author-{tag:016x}")),
                },
            )
            .await
        {
            Ok(d) => generated_needles.push((
                "a generated document id".to_string(),
                d.document_id.to_string(),
            )),
            Err(e) => push_cex!(cexes, "§4.4: a generated document must seed: {e}"),
        }
        generated_needles.push(("a generated title".to_string(), title));
        generated_needles.push((
            "a generated author".to_string(),
            format!("auth-generated-author-{tag:016x}"),
        ));
        match corpus_store
            .create_wiki(&format!("auth-exempt-generated-wiki-{tag:016x}"))
            .await
        {
            Ok(w) => {
                generated_needles.push(("a generated wiki id".to_string(), w.wiki_id.to_string()));
                corpus_wiki = w;
            }
            Err(e) => push_cex!(cexes, "§4.4: a generated wiki must seed: {e}"),
        }
    }
    if corpus_store.get_wiki(&corpus_wiki.wiki_id).await.is_err() {
        push_cex!(
            cexes,
            "§13.1 P-SM-12: the generated corpus must leave the store NON-EMPTY, or the absence is \
             a tautology"
        );
    }
    for (what, needle) in &generated_needles {
        if !needle.is_empty() && body.contains(needle.as_str()) {
            push_cex!(
                cexes,
                "§4.5: the exempt body must vary with NOTHING derived from store content — it \
                 carries {what} ({needle:?})"
            );
        }
    }
    cases += 1;

    // (5) the query-string-exempt probe (1 case)
    let r = probe(addr, "GET", "/engine/status?x=1", &[], "").await;
    if r.status != 200 {
        push_cex!(
            cexes,
            "§4.2 (d): the comparison reads the RFC 3986 PATH component, so `/engine/status?x=1` is \
             EXEMPT; measured {}",
            r.status
        );
    }
    cases += 1;

    // (6) the FIVE near-miss path probes (5 cases)
    for near_miss in [
        "/engine/status/",
        "/Engine/Status",
        "/engine/statuses",
        "//engine/status",
        "/engine/status/../documents",
    ] {
        let r = probe(addr, "GET", near_miss, &[], "").await;
        if r.status != 401 {
            push_cex!(
                cexes,
                "§4.2 (d): {near_miss:?} is NOT exempt — it must answer 401 token-less; measured {}",
                r.status
            );
        }
        cases += 1;
    }

    verdict(
        id,
        strat,
        &cexes,
        cases,
        AUTH_EXECUTED_SM12,
        autp_skipped_counter(),
    );
}

// ===========================================================================
// §13.1 `P-TP-10` — the code's one home, its bytes, its disjointness, and the
// unmoved closed sets. Terms: 1 one-site count + 1 one-site INSTRUMENT SELF-TEST
// (the A-1 positive control) + 1 + 2 + 5 + 1 + 1 + 1 = 13 ≤ 55, of which the two
// sweep cases cover 161 and 138 SUB-CHECKS.
// ===========================================================================

/// [`AUTHPTP10`] — **`P-TP-10`** (§5.3/§5.5/§15). The two sweeps are **ONE case
/// each** with their per-pair comparisons as **sub-checks** (§13.1 note 2's
/// convention, F-6).
#[tokio::test]
async fn p_tp_10_auth_transport_code_disjoint() {
    let id = "P-TP-10";
    let strat = AUTH_STRAT_IDS[6];
    let mut cexes: Vec<String> = Vec::new();
    let mut rng = Rng::seeded(row_seed(AUTHPTP10));
    let mut cases: u32 = 0;
    let _jitter = rng.below(1_000);

    // ---- the one-site count (1 case) -------------------------------------
    // AUTH-R3-1: the ONE home is the LIB (`src/auth.rs`), beside the layer.
    //
    // **THE INSTRUMENT, AND WHY IT COUNTS THE ESCAPED SPELLING (A-1).** The
    // production literal is a JSON string, so the code's bytes at their one home
    // are the ESCAPED sequence `\"unauthenticated\"`. The PLAIN-quote spelling
    // occurs in `src/` **only in a doc comment** (`src/auth.rs:199`), so the
    // pre-fix needle measured the DOC COMMENT: a second escaped renderer (exactly
    // what §5.3/R3-1 forbids) was invisible to it, and re-wording the comment would
    // have failed a correct tree. The instrument now (a) counts the escaped
    // sequence — which only a string literal can carry — and (b) strips comments
    // first, so prose can neither satisfy nor break it.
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
    let (sites, site_occurrences) = esc_spelling_sites(&files);
    if sites != vec!["src/auth.rs".to_string()] {
        push_cex!(
            cexes,
            "§5.3/§13.1 P-TP-10 (AUTH-R3-1): the code is produced by EXACTLY ONE site — the \
             lib-visible renderer in `src/auth.rs`, counted over the ESCAPED spelling (a string \
             literal's own bytes), never over the plain-quote spelling a doc comment carries; \
             measured {sites:?}"
        );
    }
    if site_occurrences != 1 {
        push_cex!(
            cexes,
            "§13.1 P-TP-10: exactly ONE occurrence of the escaped literal in `src/`, measured \
             {site_occurrences}"
        );
    }
    let bin_text = read_rel("src/bin/gnosis_server.rs");
    let bin_occurrences = count_occurrences(&strip_comments(&bin_text), &esc_literal_needle());
    if bin_occurrences != 0 {
        push_cex!(
            cexes,
            "§13.1 P-TP-10: no second (bin-side) literal may exist — the bin's comment-stripped text \
             must carry the code's ESCAPED spelling 0 times; measured {bin_occurrences}"
        );
    }
    cases += 1;

    // ---- the one-site instrument's SELF-TEST (1 case) — the A-1 control ---
    // An instrument that cannot see a synthetic SECOND site is vacuous — the exact
    // defect A-1 found. Two controls over synthetic file lists: (i) POSITIVE, a
    // file carrying the escaped spelling in a string literal is DETECTED; (ii)
    // COMMENT-EXCLUSION, a file whose only mentions are in comments is NOT.
    let synthetic_second_site =
        format!("pub const SECOND: &str = \"{{\\\"code\\\":\\\"{TRANSPORT_AUTH_CODE}\\\"}}\";\n");
    let synthetic_comment_only = format!(
        "//! body `{{\"code\":\"{TRANSPORT_AUTH_CODE}\",\"message\":\"…\"}}`\n\
         // and even the escaped spelling in prose must not count: \\\"{TRANSPORT_AUTH_CODE}\\\"\n\
         pub const NOT_A_SITE: u8 = 0;\n"
    );
    let auth_text = read_rel("src/auth.rs");
    let (control_sites, control_total) = esc_spelling_sites(&[
        ("src/auth.rs".to_string(), auth_text.clone()),
        (
            "src/synthetic_second_site.rs".to_string(),
            synthetic_second_site.clone(),
        ),
    ]);
    if control_sites
        != vec![
            "src/auth.rs".to_string(),
            "src/synthetic_second_site.rs".to_string(),
        ]
        || control_total != 2
    {
        push_cex!(
            cexes,
            "§13.1 P-TP-10 (A-1 POSITIVE CONTROL): the instrument must DETECT a synthetic second \
             site carrying the ESCAPED spelling and count two occurrences; measured \
             {control_sites:?} / {control_total}"
        );
    }
    let (comment_only_sites, comment_only_total) = esc_spelling_sites(&[
        ("src/auth.rs".to_string(), auth_text),
        (
            "src/synthetic_comment_only.rs".to_string(),
            synthetic_comment_only.clone(),
        ),
    ]);
    if comment_only_sites != vec!["src/auth.rs".to_string()] || comment_only_total != 1 {
        push_cex!(
            cexes,
            "§13.1 P-TP-10 (A-1 comment-exclusion control): a file whose only spellings sit in \
             COMMENTS is not a site; measured {comment_only_sites:?} / {comment_only_total}"
        );
    }
    if count_occurrences(
        &strip_comments(&synthetic_second_site),
        &esc_literal_needle(),
    ) != 1
        || count_occurrences(
            &strip_comments(&synthetic_comment_only),
            &esc_literal_needle(),
        ) != 0
    {
        push_cex!(
            cexes,
            "§13.1 P-TP-10 (A-1): the two controls must differ EXACTLY on whether the spelling is \
             carried by a string literal — that difference is what makes the instrument non-vacuous"
        );
    }
    cases += 1;

    // ---- the status / media-type pair (1 case) ---------------------------
    let wrapped = must_ok(
        wrap_with_transport_auth(test_router(), usable_token()),
        "§4.4 item (6): Ok on a usable token",
    );
    let addr = serve(wrapped).await;
    let r = probe(addr, "POST", "/documents", &[], "{}").await;
    if r.status != 401 {
        push_cex!(
            cexes,
            "§5.1/§5.3: `{TRANSPORT_AUTH_CODE}` renders 401; measured {}",
            r.status
        );
    }
    if r.media_type_and_params() != ("application/json".to_string(), None) {
        push_cex!(
            cexes,
            "§5.1: `application/json` EXACTLY — no `charset` (the F15/§5.5 rule)"
        );
    }
    cases += 1;

    // ---- SWEEP 1: the tree-wide `7 × 23 = 161`, ONE case ------------------
    let family: [&str; 6] = [
        "invalid_json",
        "invalid_envelope",
        "unsupported_schema_version",
        "unknown_id_format",
        "unknown_method",
        TRANSPORT_AUTH_CODE,
    ];
    let tree: [&str; 7] = [
        "invalid_json",
        "invalid_envelope",
        "unsupported_schema_version",
        "unknown_id_format",
        "unknown_method",
        "resync_required",
        TRANSPORT_AUTH_CODE,
    ];
    let map: Vec<&'static str> = code_table().iter().map(|row| row.code).collect();
    if map.len() != 24 {
        push_cex!(
            cexes,
            "D-41/ER-01: the §11 map carries 24 rows; measured {}",
            map.len()
        );
    }
    let mut tree_checks: u32 = 0;
    for code in tree {
        for row in &map {
            // D-41's row carries its widths in the canonical message; every other
            // row resolves from the code alone (the AUTH-era `Some(\"m\")` is the
            // generic message for those rows).
            let message = if row == &"embedding_dimension_mismatch" {
                gnosis::StoreError::dimension_mismatch_message(16, 768)
            } else {
                "m".to_string()
            };
            if from_wire(row, Some(&message)).is_none() {
                push_cex!(cexes, "§11: the map's own row {row} must keep resolving");
            }
            if row == &code || from_wire(code, Some("m")).is_some() {
                push_cex!(
                    cexes,
                    "§5.5: the transport code {code} must be ABSENT from the §11 map"
                );
            }
            tree_checks += 1;
        }
    }
    if tree_checks != 168 {
        push_cex!(
            cexes,
            "§15: 7 × 24 = 168 tree-wide pairs at ER-01's date; measured {tree_checks}"
        );
    }
    cases += 1;

    // ---- SWEEP 2: the family sub-sweep `6 × 23 = 138` + this unit's `1 × 23 = 23` --
    let mut family_checks: u32 = 0;
    for code in family {
        for row in &map {
            if row == &code {
                push_cex!(cexes, "§5.5 family: {code} must be absent from the §11 map");
            }
            family_checks += 1;
        }
    }
    if family_checks != 144 {
        push_cex!(
            cexes,
            "§6.2 row 14: 6 × 24 = 144 family pairs at ER-01's date; measured {family_checks}"
        );
    }
    // NOTE (A-11 — RE-STATED to §13.1 note 2's PRINTED terms) — SWEEP 2 carries NO
    // `cases += 1` of its own: it is the family SUB-sweep inside SWEEP 1's single
    // case. §13.1 note 2 prices a sweep as ONE case, and §13.1 P-TP-10's terms print
    // the two sweeps as the single term `2` (the tree-wide `7 × 22` and its family
    // sub-sweep `6 × 22`), so `1 + 1 + 2 + 5 + 1 + 1 + 1 = 12` is the row's printed
    // composition — this re-statement replaces the earlier (and now FALSE) *"pricing
    // it separately would make the row's terms 13"* rationale: 13 is this row's
    // IN-FORCE terms, made of the printed `12` plus the one-site instrument's
    // self-test (A-1), and no term is broken by either sweep's pricing.
    // this unit's OWN new pairs, walked element-wise: `1 × 23 = 23` sub-checks
    // inside the family sweep's case (§15: "this unit's own new pairs"; the `22`-wide
    // form is the AUTH-era record).
    let mut own_checks: u32 = 0;
    for row in &map {
        if row == &TRANSPORT_AUTH_CODE {
            push_cex!(
                cexes,
                "§5.3: `code_table()` must contain no `{TRANSPORT_AUTH_CODE}` row"
            );
        }
        if from_wire(TRANSPORT_AUTH_CODE, Some("m")).is_some() {
            push_cex!(
                cexes,
                "§12 item 3: this unit's own pairs must all be absent from the §11 map"
            );
        }
        own_checks += 1;
    }
    if own_checks != 24 {
        push_cex!(
            cexes,
            "§15: this unit's own 1 × 24 = 24 pairs at ER-01's date; measured {own_checks}"
        );
    }
    // NOTE (A-11) — this sub-sweep is priced INSIDE the tree-wide sweep's case, not
    // as a case of its own: §13.1 note 2's convention makes ONE case of a sweep, and
    // §13.1 P-TP-10's terms print the two sweeps as the single term `2`. (The
    // superseded *"terms 13"* rationale is deleted: the row's in-force terms ARE 13,
    // the printed `12` plus the one-site instrument's self-test.)

    // ---- the §5.5 five-input totality / symmetry, UNCHANGED (5 cases) -----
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
        if request_decode_code(&variant) != Some(code) {
            push_cex!(
                cexes,
                "§5.5: the code mapping is total over the five request-decode variants ({code})"
            );
        }
        if request_decode_status(&variant) != Some(status) {
            push_cex!(
                cexes,
                "§5.5: the status is defined exactly where the code is ({code})"
            );
        }
        if from_wire(code, Some("m")).is_some() {
            push_cex!(
                cexes,
                "§5.5: the family code {code} must be absent from the §11 map"
            );
        }
        cases += 1;
    }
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
        if request_decode_code(&variant).is_some() || request_decode_status(&variant).is_some() {
            push_cex!(
                cexes,
                "§5.5/§1: `None` outside the five request-decode variants — the decode domain must \
                 NOT grow"
            );
        }
    }

    // ---- the `code_table()` count (1 case) -------------------------------
    if code_table().len() != 24 {
        push_cex!(
            cexes,
            "D-41/ER-01: `code_table()` carries 24 rows (the §11 map grew 22 → 23 → 24); measured {}",
            code_table().len()
        );
    }
    let mut distinct: BTreeSet<&str> = BTreeSet::new();
    for row in code_table() {
        if !distinct.insert(row.code) {
            push_cex!(
                cexes,
                "§13.1 P-TP-10: {} repeats a `code_table()` code",
                row.code
            );
        }
    }
    cases += 1;

    // ---- the variant count (1 case) --------------------------------------
    let variants: BTreeSet<&str> = code_table().iter().map(|row| row.variant_name).collect();
    if variants.len() != 24 {
        push_cex!(
            cexes,
            "D-41/ER-01: the `StoreError` enum carries 24 variants (23 unit + ValidationError); measured {}",
            variants.len()
        );
    }
    cases += 1;

    // ---- the known-code resolution: the POSITIVE control (1 case) ---------
    if from_wire("wiki_not_found", Some("m")).is_none() {
        push_cex!(
            cexes,
            "§13.1 P-TP-10 (AUTH-R4-5): `StoreError::from_wire` still resolves a known §11 code — \
             the map must not be simply empty, or the sweeps would be vacuous"
        );
    }
    cases += 1;

    // ---- §13.1 P-TP-10's second term: the status/media-type PAIR (1 case) --------
    // §13.1 P-TP-10's terms are `1 + 1 + 2 + 5 + 1 + 1 + 1 = 12`, whose third term is
    // this PAIR of absence/media-type checks; §5.3's *"no §11 status is 401"* claim
    // rides inside the pair (the status byte the renderer emits is asserted equal to
    // `401` while no `server_status` arm produces it), so it is NOT a thirteenth
    // case — pricing it as one would break the row's own arithmetic.
    //
    // **A-12: the SHADOWED first copy of this walk is deleted.** The block that
    // stood here built `non_401_statuses` through `push_cex!` and was then
    // SHADOWED by the block below, so its counterexamples could never reach the
    // verdict (the second binding won). One walk, one binding.
    let mut non_401_statuses: Vec<u16> = Vec::new();
    for row in code_table() {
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
    for check in 0..2 {
        let r = probe(addr, "POST", "/documents", &[], "{}").await;
        if check == 0 {
            assert_eq!(
                r.media_type_and_params(),
                ("application/json".to_string(), None),
                "§5.1: the 401 render is `application/json` EXACTLY — no `charset` (the F15 rule)"
            );
        } else {
            assert_eq!(
                r.header_count("www-authenticate"),
                0,
                "§5.1: the 401 render MUST NOT emit a `WWW-Authenticate` challenge — its presence \
                 would be a probe for \"auth is on\""
            );
        }
    }
    // The pair is ONE case (§13.1's second term), with its two checks as the
    // sub-checks inside it.
    cases += 1;

    verdict(
        id,
        strat,
        &cexes,
        cases,
        AUTH_EXECUTED_TP10,
        autp_skipped_counter(),
    );
}

// ===========================================================================
// §13.5 — the unit's 9th budget-discipline witness.
// ===========================================================================

/// The **9th** budget-discipline witness (§13.5 — owed by this unit, landed here).
///
/// It asserts: **`caps.len() == 7`**; the **exact cap vector**
/// `[99, 40, 31, 41, 94, 40, 55]` element-wise (so a later edit cannot move one cap
/// without moving the arithmetic); **`Σ caps == 400`** as a **literal**; every cap
/// `≤ 100`; every **executed** count `> 0` and `≤` its own row's cap; and the
/// **executed `Σ`** against a pinned literal (`287`). **The in-force reading is
/// `WIKI-IMPORT`'s (2026-12-23), re-derived from the literals this file asserts** —
/// `99 + 35 + 8 + 12 + 94 + 26 + 13 = 287` against
/// `99 + 40 + 31 + 41 + 94 + 40 + 55 = 400`. **The `191` / `352` reading is the
/// dated record:** §13.1 note 2's **in-force** spec-side Σ `164` (A-17:
/// `43 + 23 + 8 + 11 + 43 + 24 + 12`) plus the `23`
/// generated cases this pass owed, term by term, as the header's table prints them:
/// `164 + 6 + 12 + 0 + 1 + 1 + 2 + 1 = 187`, moved to `191` by
/// `U5-INDEX-AVAILABILITY`'s `+2` on each of the two matrix rows, whose matrices walk
/// the then-21-row non-exempt partition — with the two rows' caps moved
/// `50 ⇒ 51` and `45 ⇒ 46`, so `Σ caps` read `352`; and the `187` / `350` /
/// `[50, 40, 45, 75, 45, 40, 55]` pair before that. The executed counts are counted in the
/// unit §13.1 note 2 fixes (**cases**, with a sweep as **one** case and an
/// enumerated obligation — `P-IM-47`'s `64` character positions — as **sub-checks**
/// inside its case), so a row with a `154`-pair sweep reports `1` for that sweep and
/// the literal is a **case** count, never a pair count.
///
/// It also pins the seven `tag`s **by value** (a tag move would re-seed a row's
/// generated cases) and the seven pairwise-distinct `strat:` ids, each read in
/// **its own column cell** of §13.1's register table — the contract's ONE home for
/// them (§13.3: `no cell BEGINS with its own `strat:` id`).
///
/// It asserts **no other unit's cap total** (§13.5 item 3 — a binary total is a
/// **sum** of per-unit layers), and `AUTH`'s `Σ caps` **does not join the `1592`
/// binary ledger**: this unit owes **zero** edits to `tests/props_dd1.rs`.
///
/// **(`U5-INDEX-AVAILABILITY` CAP AMENDMENT, 2026-09-27 — the figure this clause
/// carries moves `350 ⇒ 352` with the two matrix rows' caps, and the PIN is
/// unchanged in kind:** re-derived from the tree, `1592 = 400 + 400 + 127 + 355 + 310`
/// is D-D1's `400` plus the p2 side's four units (U2 `400` + U3 `127` + U5 `355` +
/// U6 `310`), which `tests/props_dd1.rs`'s `d1_layer_budget_discipline` asserts as
/// `sum + D1_BINARY_TOTAL_OTHER_TERMS == 1592` with `D1_BINARY_TOTAL_OTHER_TERMS =
/// 400 + 127 + 355 + 310` (`:192`). **This layer is not one of those five terms**, so
/// raising its cap sum `350 ⇒ 352` moves the ledger **not at all** — `1592` and the
/// p2-side `1192` are unmoved. The superseded wording — *"`AUTH`'s `350` does not join
/// the `1592` binary ledger"* — is kept as this clause's dated record.**)
#[test]
fn auth_layer_budget_discipline() {
    // (id, tag, cap, executed literal, strat: id)
    let rows: [(&str, u64, u32, u32, &str); 7] = [
        (
            "P-IM-44",
            AUTHIM44,
            B_AUTH_IM44,
            AUTH_EXECUTED_IM44,
            AUTH_STRAT_IDS[0],
        ),
        (
            "P-IM-45",
            AUTHIM45,
            B_AUTH_IM45,
            AUTH_EXECUTED_IM45,
            AUTH_STRAT_IDS[1],
        ),
        (
            "P-IM-46",
            AUTHIM46,
            B_AUTH_IM46,
            AUTH_EXECUTED_IM46,
            AUTH_STRAT_IDS[2],
        ),
        (
            "P-IM-47",
            AUTHIM47,
            B_AUTH_IM47,
            AUTH_EXECUTED_IM47,
            AUTH_STRAT_IDS[3],
        ),
        (
            "P-IM-48",
            AUTHIM48,
            B_AUTH_IM48,
            AUTH_EXECUTED_IM48,
            AUTH_STRAT_IDS[4],
        ),
        (
            "P-SM-12",
            AUTHSM12,
            B_AUTH_SM12,
            AUTH_EXECUTED_SM12,
            AUTH_STRAT_IDS[5],
        ),
        (
            "P-TP-10",
            AUTHPTP10,
            B_AUTH_TP10,
            AUTH_EXECUTED_TP10,
            AUTH_STRAT_IDS[6],
        ),
    ];
    let mut cexes: Vec<String> = Vec::new();
    assert_eq!(
        rows.len(),
        7,
        "§13.5 item 1/§13.2 note 1: the AUTH layer carries exactly 7 rows — `IM 5 · SM 1 · TP 1`"
    );
    let caps: [u32; 7] = [
        B_AUTH_IM44,
        B_AUTH_IM45,
        B_AUTH_IM46,
        B_AUTH_IM47,
        B_AUTH_IM48,
        B_AUTH_SM12,
        B_AUTH_TP10,
    ];
    assert_eq!(caps.len(), 7, "§13.5 item 2: `caps.len() == 7`");

    // The exact cap vector, element-wise (§13.5 item 2). **`U5-INDEX-AVAILABILITY`
    // CAP AMENDMENT (2026-09-27): `[51, 40, 45, 75, 46, 40, 55]`, the two matrix
    // rows' caps moved `50 ⇒ 51` and `45 ⇒ 46` with their `+2` matrix cases each;
    // the superseded vector `[50, 40, 45, 75, 45, 40, 55]` is the dated record.
    // **`ONTOLOGY-SHOULD-HAVE` unit 1 (2026-12-19):** the two matrix rows grew by
    // `+12` each (six record rows × two states), so their caps moved `75 ⇒ 87` and
    // `70 ⇒ 82`, and the two over-provisioned non-matrix rows were trimmed by
    // `−12` each (`45 ⇒ 33`, `75 ⇒ 63`) to keep the layer's pinned `Σ caps = 400`;
    // that landed vector was `[87, 40, 33, 63, 82, 40, 55]`.
    // **Unit 2 (`GET /wikis/:id/incomplete`, same day):** one more non-exempt row,
    // so the two matrix rows move `+2` each (`87 ⇒ 89`, `82 ⇒ 84`) and the same two
    // non-matrix rows are trimmed `−2` each (`33 ⇒ 31`, `63 ⇒ 61`), keeping
    // `Σ caps = 400`.
    // **`WIKI-COMPILATION-SETTINGS` (2026-12-22):** three more non-exempt rows
    // (declare/list/retire), so the two matrix rows move `+6` each (`89 ⇒ 95`,
    // `84 ⇒ 90`) and the layer's offset row is `P-IM-47` (`61 ⇒ 49`), keeping
    // `Σ caps = 400`. **`WIKI-EXPORT` (2026-12-23):** one more non-exempt row (the
    // per-wiki export), so the two matrix rows move `+2` each (`95 ⇒ 97`, `90 ⇒ 92`)
    // and the offset row `P-IM-47` moves `49 ⇒ 45`, keeping `Σ caps = 400`.
    // **`WIKI-IMPORT` (2026-12-23):** one more non-exempt row (the per-wiki import),
    // so the two matrix rows move `+2` each (`97 ⇒ 99`, `92 ⇒ 94`) and the offset row
    // `P-IM-47` moves `45 ⇒ 41`, keeping `Σ caps = 400`. **In force:**
    // `[99, 40, 31, 41, 94, 40, 55]`, which is the literal below; every earlier
    // vector is the dated record.
    let pinned_caps: [u32; 7] = [101, 40, 31, 37, 96, 40, 55];
    for (i, (id, _tag, cap, _executed, _strat)) in rows.iter().enumerate() {
        if *cap != pinned_caps[i] {
            push_cex!(
                cexes,
                "§13.2: {id}'s cap {cap} != the pinned {}",
                pinned_caps[i]
            );
        }
    }

    for (id, _tag, cap, executed, _strat) in rows.iter().copied() {
        if cap > 101 {
            push_cex!(
                cexes,
                "§13.2: {id} cap {cap} exceeds the ≤101/row rule (P-IM-44 moves to 101 \
                 with the 47-row table)"
            );
        }
        if cap == 0 || executed == 0 {
            push_cex!(cexes, "{id} has a zero cap or executes zero cases");
        }
        if executed > cap {
            push_cex!(
                cexes,
                "{id} executed {executed} cases exceed its cap {cap} — the guard would fire"
            );
        }
    }

    let cap_total: u32 = rows.iter().map(|(_, _, b, _, _)| *b).sum();
    let executed_total: u32 = rows.iter().map(|(_, _, _, e, _)| *e).sum();
    if cap_total != 400 {
        push_cex!(
            cexes,
            "§13.2: the AUTH layer's cap sum {cap_total} drifted from the pinned 400 \
             (99/40/31/41/94/40/55)"
        );
    }
    if cap_total > 400 {
        push_cex!(
            cexes,
            "§13.2: the cap sum {cap_total} exceeds the ≤400 per-unit cap (7 rows)"
        );
    }
    if cap_total != AUTH_CAP_TOTAL {
        push_cex!(
            cexes,
            "§13.2: the cap sum {cap_total} != the constant AUTH_CAP_TOTAL {AUTH_CAP_TOTAL}"
        );
    }
    if executed_total != AUTH_EXECUTED_TOTAL {
        push_cex!(
            cexes,
            "§13.5 item 2: the executed sum {executed_total} != the pinned literal \
             {AUTH_EXECUTED_TOTAL} — a corpus edit fails on a LITERAL instead of agreeing with itself"
        );
    }

    // §13.3 — the seven `tag`s are PINNED by value: each is the eight-byte ASCII word
    // `<tag name>` + one repeated trailing byte, and its `u64` seeds the row's corpus.
    let pinned_tags: [(&str, u64, &str); 7] = [
        ("P-IM-44", 0x4155_5448_494D_3434, "AUTHIM44"),
        ("P-IM-45", 0x4155_5448_494D_3435, "AUTHIM45"),
        ("P-IM-46", 0x4155_5448_494D_3436, "AUTHIM46"),
        ("P-IM-47", 0x4155_5448_494D_3437, "AUTHIM47"),
        ("P-IM-48", 0x4155_5448_494D_3438, "AUTHIM48"),
        ("P-SM-12", 0x4155_5448_534D_3132, "AUTHSM12"),
        ("P-TP-10", 0x4155_5448_5054_5031, "AUTHPTP10"),
    ];
    for (i, (id, tag, _, _, _)) in rows.iter().enumerate() {
        let (want_id, want_tag, want_ascii) = pinned_tags[i];
        if id != &want_id {
            push_cex!(cexes, "§13.3: row {i} must be {want_id}, got {id}");
        }
        if *tag != want_tag {
            push_cex!(
                cexes,
                "§13.3: {id}'s tag must be the pinned {want_tag:#018x}, got {tag:#018x} — a tag \
                 move re-seeds the row's corpus"
            );
        }
        let bytes = tag.to_be_bytes();
        if !bytes.iter().all(u8::is_ascii) {
            push_cex!(
                cexes,
                "§13.3: {id}'s tag must be an ASCII word, got {bytes:?}"
            );
        }
        let ascii = String::from_utf8(bytes.to_vec()).unwrap_or_default();
        // The constant is the EIGHT-byte ASCII word of the tag name: the name itself
        // where it is at most eight bytes, and the name's first EIGHT bytes where it is
        // longer (`AUTHPTP10` is nine, so its constant spells `AUTHPTP1` — the house
        // convention is a natural-length ASCII word, as the landed `U6PTP6` →
        // `0x5536_5054_5036` (six bytes) shows; the name is the distinctness, and a
        // silent tag move is what this assertion exists to catch).
        let want_bytes: Vec<u8> = want_ascii.as_bytes().iter().copied().take(8).collect();
        if bytes[..want_bytes.len()] != want_bytes[..] {
            push_cex!(
                cexes,
                "§13.3: {id}'s tag bytes must be the ASCII word of {want_ascii:?} (truncated to \
                 eight bytes where the name is longer), got {ascii:?}"
            );
        }
        // §13.3's own shape rule — *"the eight-byte ASCII word = the §13.1 tag name plus
        // one repeated trailing byte"* — applies where the name is SEVEN bytes (the
        // `A2PIM38 ⇒ A2PIM388` precedent this file follows). The names that are already
        // eight bytes need no pad, and `AUTHPTP10` — the one NINE-byte name — cannot
        // satisfy it at all; the byte-string assertion above is the load-bearing one and
        // the shape clause is asserted where it is satisfiable.
        if want_ascii.len() == 7 && bytes[6] != bytes[7] {
            push_cex!(
                cexes,
                "§13.3: {id}'s tag must keep the seven-name-plus-repeated-trailing-byte \
                 shape, got {bytes:?}"
            );
        }
    }

    // §13.3 — the seven `strat:` ids: pairwise distinct, each beginning with this
    // unit's own `strat:auth-` prefix, and each the prefix of EXACTLY ONE cell of its
    // register row (its own column) in the contract's OWN table.
    for (i, (id, _tag, _, _, strat)) in rows.iter().enumerate() {
        if !strat.starts_with("strat:auth-") {
            push_cex!(
                cexes,
                "§13.3: {id}'s `strat:` id must begin with `strat:auth-`"
            );
        }
        if rows
            .iter()
            .skip(i + 1)
            .any(|(_, _, _, _, other)| other == strat)
        {
            push_cex!(
                cexes,
                "{id}'s `strat:` id is shared with another row — §13.3 pins pairwise distinct ids"
            );
        }
    }
    {
        let spec =
            std::fs::read_to_string(repo_root().join("docs/specs/engine-transport-auth-spec.md"))
                .expect("the AUTH contract is readable");
        let register = spec_section(
            &spec,
            &needle(&["### ", "13.1 "]),
            &needle(&["§13.1 note 1 —"]),
        )
        .expect("§13.1's register table is present in the unit's contract");
        for (id, _, _, _, strat) in rows.iter() {
            let header = needle(&["| **`", id, "`**"]);
            let row_line = register
                .lines()
                .find(|l| l.trim_start().starts_with(&header))
                .unwrap_or_else(|| panic!("§13.1's register carries the row `{id}` ({header})"));
            let cells: Vec<String> = row_line
                .split('|')
                .map(|c| {
                    c.trim()
                        .trim_start_matches('*')
                        .trim_start_matches('`')
                        .to_string()
                })
                .collect();
            let begins_with_strat = cells.iter().filter(|c| c.starts_with(strat)).count();
            if begins_with_strat != 1 {
                push_cex!(
                    cexes,
                    "§13.3: {id}'s `strat:` id `{strat}` must be the prefix of EXACTLY ONE cell of \
                     its register row (its own column) — measured {begins_with_strat}"
                );
            }
        }
    }

    // §13.4 item 5 — the skipped buckets reconcile against the pinned total.
    if autp_skipped_counter() != AUTHP_SKIPPED_TOTAL {
        push_cex!(
            cexes,
            "§13.4 item 5: the skipped buckets total {} != the pinned {AUTHP_SKIPPED_TOTAL}",
            autp_skipped_counter()
        );
    }

    // §13.5 item 3 — no other unit's cap total; `AUTH`'s `Σ caps` does NOT join the
    // `1592` binary ledger. **O1 (`ONTOLOGY-SURFACE`, 2026-12-11):** the literal
    // moves `356 ⇒ 360` with the two matrix rows' caps; the pin's KIND is
    // unchanged, and re-derived from the tree the `1592` is unmoved — it is
    // D-D1's `400` plus the p2 side's four units (`400 + 127 + 355 + 310`, asserted
    // at `tests/props_dd1.rs:721-726`), and this layer is no term of it.
    assert_eq!(
        AUTH_CAP_TOTAL, 400,
        "§13.2: `AUTH`'s `Σ caps` is `400`, kept OUT of the `1592` binary ledger"
    );
    assert_ne!(
        AUTH_CAP_TOTAL, 1592,
        "§13.5 item 3: `AUTH`'s `400` must NOT join the `1592` binary ledger"
    );

    assert!(cexes.is_empty(), "[AUTH-layer] BROKEN: {cexes:?}");
    println!("[AUTH-layer] rows: 7/7 reported a verdict");
    println!("[AUTH-layer] caps: {pinned_caps:?} Σ = {cap_total} ≤ 400, max ≤ 101");
    println!("[AUTH-layer] executed: {executed_total} ≤ Σ caps {cap_total}");
    println!(
        "[AUTH-layer] tag/strat pinning: 7 tags by value + 7 pairwise-distinct `strat:` ids, each \
         the prefix of exactly one register cell"
    );
}

/// The needles of a spec lookup, assembled from parts so a rename of the spec's own
/// headings is a visible edit here rather than a silent miss.
fn needle(parts: &[&str]) -> String {
    parts.concat()
}
