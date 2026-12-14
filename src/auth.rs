//! §AUTH — the engine's **transport-authentication** unit.
//!
//! Contract: `docs/specs/engine-transport-auth-spec.md` (§0's SEAM-ITEM NUMBERS
//! pin, §3's spawn-channel hand-over, §4's per-request layer, §5's `401` bytes
//! and §5.5's closed family, §7's secret lifecycle, §8's three fail-closed
//! triggers and the FIVE-move boot order).
//!
//! The engine generates **32 CSPRNG bytes** per boot, hands them to the consumer
//! as **one labelled line on the spawned process's stdout before the loopback
//! bind**, and enforces them through **one outermost per-request layer** wrapping
//! the whole router — every route, both SSE paths and both paged reads included,
//! with **only** `/engine/status` exempt as a **path-component** comparison. An
//! unauthenticated request is answered `401` with the §5.1 three pinned bytes
//! (byte-identical across every failing presentation, so the refusal is not an
//! oracle). None of it is a §11 row, a `StoreError` variant or a `DecodeError`
//! variant, and it adds **no** configuration read.
//!
//! **D-43 (2026-12-14): the hand-over is emitted FIRST** — before the boot's
//! provider probe/measurement and before the store open — because the
//! spawn-channel handshake is liveness-critical. The bin's order is `generate →
//! construct/validate → hand-over → provider/store work → wrap → bind`; a boot
//! that later refuses still prints its one-line diagnostic and exits non-zero,
//! and the consumer discards the already-emitted token (§8.3).
//!
//! The lib's default is **auth-OFF**: the seam is a **wrapper** over an
//! already-built `axum::Router`, so a router assembled without calling it is not
//! wrapped (there is no OFF entry point and no OFF switch). The bin is the one
//! production caller, at step **14b**.

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

/// §4.2 (d) — the **ONE** exempt byte-string. Equality is the only relation used:
/// no prefix match, no suffix match, no case folding, no dot-segment
/// normalization, and the query is never consulted.
const EXEMPT_PATH: &str = "/engine/status";

/// §7.2 — the canonical secret length: `32` bytes ⇒ `64` lower-case hex
/// characters.
const DECLARED_SECRET_BYTES: usize = 32;

/// §7.3 — the hand-over frame's **fixed** prefix. The token is the frame's only
/// variable part.
const FRAME_PREFIX: &str = "gnosis-server: transport token: ";

/// §4.6 — the presentation scheme, matched **case-insensitively** (RFC 7235).
/// The token itself is case-sensitive.
const BEARER_SCHEME: &[u8] = b"Bearer";

/// §7.2 — the lower-case hex alphabet.
const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// §4.4 item (1) — the **token type**.
///
/// **Opaque by construction** (§7.4): it exposes no `Debug`, no `Display`, no
/// `Clone`, no `serde` implementation and **no byte-slice accessor**. Its bytes
/// leave the type by exactly two routes — the hand-over frame and the
/// constant-time comparison — and it is resident in process memory only, never
/// written to a file, a socket, a log or a store.
pub struct AuthToken {
    bytes: [u8; DECLARED_SECRET_BYTES],
}

/// §4.4 — the seam's **ONE** error type: a set of **unit** variants, one per
/// refusal class. It carries no token bytes, no length, no presented value and
/// no path, so it is not an escape hatch out of [`AuthToken`].
#[derive(Debug)]
pub enum TransportAuthError {
    /// The declaration carried no usable token (empty / wrong length) ⇒ refuse, never wrap.
    UnusableToken,
    /// The OS CSPRNG call failed ⇒ refuse, never proceed with a predictable buffer (trigger 3, §8.1).
    CspRngUnavailable,
}

/// §4.4 item (2) — the **fallible, lib-visible constructor** (`AUTH-R3-2`).
///
/// Called with **`32`** bytes ⇒ `Ok(token)` wrapping them; called with an
/// **empty** slice or a slice whose length is **not `32`** ⇒
/// `Err(TransportAuthError::UnusableToken)`. This `Err` is **trigger 1's
/// drivable home** (§8.1). It returns no `Option`, no panic and no
/// partially-built token, and it **does not mint entropy**: the bytes are the
/// declaration's own.
///
/// **Its two callers, both named so the count is checkable:** the generator
/// (below) calls it internally, so a generated token is by construction a valid
/// `AuthToken` and there is still exactly **one** generation site; and a
/// `cargo test` target constructs the empty / short-slice input directly — the
/// only way trigger 1's input exists at all.
pub fn try_from_declared_bytes(bytes: &[u8]) -> Result<AuthToken, TransportAuthError> {
    let declared: [u8; DECLARED_SECRET_BYTES] = match bytes.try_into() {
        Ok(declared) => declared,
        Err(_) => return Err(TransportAuthError::UnusableToken),
    };
    Ok(AuthToken { bytes: declared })
}

/// §7.1 item (3) — the **generator**: the **only** source of generated tokens,
/// drawing `32` bytes from the OS CSPRNG (`getrandom` 0.2's fallible call) once
/// per boot process.
///
/// Its `Err` is `TransportAuthError::CspRngUnavailable` — the **third**
/// fail-closed trigger (§8.1): a generation failure refuses the boot rather than
/// proceeding with an all-zero (predictable) buffer. The canonical shape is the
/// **type-level** `[u8; 32]` return.
pub fn generate_declared_secret() -> Result<[u8; 32], TransportAuthError> {
    let mut bytes = [0u8; DECLARED_SECRET_BYTES];
    getrandom::getrandom(&mut bytes).map_err(|_| TransportAuthError::CspRngUnavailable)?;
    try_from_declared_bytes(&bytes)?;
    Ok(bytes)
}

/// §7.2 item (4) — the **hand-over helper**: writes §7.3's frame
/// (`gnosis-server: transport token: <64 lower-case hex>` plus exactly one `\n`)
/// to the **caller-supplied** writer, then flushes it.
///
/// The error channel is the **writer's own** `std::io::Error`, **propagated** —
/// never re-spelled as a `TransportAuthError` variant and never swallowed. Its
/// failing-writer arm is §8.1's **trigger 2**: a token the consumer cannot
/// receive is a token the consumer cannot use, so the boot must not bind.
#[rustfmt::skip]
pub fn write_secret_line<W: std::io::Write>(writer: &mut W, token: &AuthToken) -> Result<(), std::io::Error> {
    let mut line = String::with_capacity(FRAME_PREFIX.len() + token.bytes.len() * 2 + 1);
    line.push_str(FRAME_PREFIX);
    for byte in token.bytes.iter() {
        line.push(HEX_DIGITS[(byte >> 4) as usize] as char);
        line.push(HEX_DIGITS[(byte & 0x0f) as usize] as char);
    }
    line.push('\n');
    writer.write_all(line.as_bytes())?;
    writer.flush()?;
    Ok(())
}

/// §4.3 item (5) — the comparison: **structurally** constant-time over the full
/// token, module-private by design.
///
/// The presented value is the token's **wire form** (§7.2: `64` lower-case hex
/// characters), so the comparison walks the token's **bytes** and their two
/// encoded nibbles, examining every one of them regardless of the presented
/// value: there is **no early exit** (no mid-body bail), **no prefix acceptance**
/// (a strict prefix can never succeed), and **no branch on the match count**
/// (nothing counts or indexes by how many bytes matched). The **wrong-length**
/// presentation is handled by the same **single final comparison** — the length
/// difference is folded into the accumulator before the loop, so a shorter or
/// longer value is refused without a pre-loop early return and without skipping
/// the byte loop.
///
/// The instrument of this property is a **source-text probe** over this one
/// fn (§4.3 rejects a timing test with its cost), which is why the shape above is
/// the row's business: this is the **only** spelling of the comparison in `src/`.
fn tokens_equal(token: &AuthToken, presented: &[u8]) -> bool {
    let mut acc: usize = (token.bytes.len() * 2) ^ presented.len();
    let mut i = 0;
    while i < token.bytes.len() {
        let high = HEX_DIGITS[(token.bytes[i] >> 4) as usize];
        let low = HEX_DIGITS[(token.bytes[i] & 0x0f) as usize];
        let candidate_high = presented.get(i * 2).copied().unwrap_or(0);
        let candidate_low = presented.get(i * 2 + 1).copied().unwrap_or(0);
        acc |= (high ^ candidate_high) as usize;
        acc |= (low ^ candidate_low) as usize;
        i += 1;
    }
    acc == 0
}

/// §4.6 — the presented value, read from the **header map** (never a
/// case-sensitive string match) under the **one** grammar the contract pins:
/// exactly one `Authorization` value, a case-insensitively matched `Bearer`
/// scheme, **exactly one** space, then the token.
///
/// Every other presentation is `None` — and a `None` is **not** a distinct
/// outcome: it renders §5.1's single `401`, byte-identical to a wrong token, so a
/// caller cannot distinguish "missing" from "malformed" from "wrong" (that
/// distinction would be an authentication oracle). No other header, and no query
/// parameter, cookie or body field, is ever consulted.
fn presented_token(headers: &HeaderMap) -> Option<&[u8]> {
    let mut values = headers.get_all(header::AUTHORIZATION).iter();
    let only = values.next()?;
    // The repeated-header form is the unauthenticated outcome: the layer does not
    // pick one value (AUTH-R4-7).
    if values.next().is_some() {
        return None;
    }
    let raw = only.as_bytes();
    let scheme = raw.get(..BEARER_SCHEME.len())?;
    if !scheme.eq_ignore_ascii_case(BEARER_SCHEME) {
        return None;
    }
    let rest = raw.get(BEARER_SCHEME.len()..)?;
    if rest.first() != Some(&b' ') {
        return None;
    }
    rest.get(1..)
}

/// §5.1/§5.3 — the **one** rendering of the unauthenticated outcome, in the lib
/// beside the layer that produces it (`AUTH-R3-1`; the bin carries **no**
/// renderer for this code):
///
/// * status **`401`**,
/// * `Content-Type: application/json` — **exactly** (no `charset` parameter),
/// * body `{"code":"unauthenticated","message":"…"}` — that **key set and
///   order**, **never** envelope-wrapped, and **never** a `WWW-Authenticate`
///   challenge (its presence would be a probe for "auth is on").
///
/// The `message` is **one fixed literal** (§5.2): it carries no presented value,
/// no token byte or prefix, no length, no path, no method and no failure reason,
/// which is what makes the three bytes **byte-identical** across all of §4.6's
/// eleven failing presentation forms.
pub fn unauthenticated_response() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        [(header::CONTENT_TYPE, "application/json")],
        UNAUTHENTICATED_BODY,
    )
        .into_response()
}

/// §5.1/§5.2 — the `401` body, spelled once as bytes so its key order and its
/// single constant message are not re-derived per request. `AUTH`'s one home for
/// the code's literal.
const UNAUTHENTICATED_BODY: &str =
    "{\"code\":\"unauthenticated\",\"message\":\"the transport token was not accepted\"}";

/// §4.2 — the per-request decision, **total over its inputs**: the exempt path
/// passes through with no token comparison and no header requirement; **every**
/// other path must present the token, and **any** failure renders §5.1's bytes.
///
/// The layer runs **before route resolution**, so an unauthenticated request
/// never reaches path matching: a token-less `POST /graph/nope` and a token-less
/// `GET /no-such-route` both answer `401`, not `404`. A failure has **no** side
/// effect: the store is never touched, no journal entry is written and `epoch()`
/// is unmoved.
async fn transport_auth_layer(
    State(token): State<Arc<AuthToken>>,
    req: Request,
    next: Next,
) -> Response {
    if req.uri().path() == EXEMPT_PATH {
        return next.run(req).await;
    }
    let admitted = match presented_token(req.headers()) {
        Some(presented) => tokens_equal(&token, presented),
        None => false,
    };
    if admitted {
        next.run(req).await
    } else {
        unauthenticated_response()
    }
}

/// §4.4 item (6) — the **ONE wrapper entry point** (the F11 lib-visible-seam
/// precedent): wraps an **already-built** `axum::Router` in the single outermost
/// per-request layer.
///
/// The lib neither builds nor owns the route set — the bin's handlers are
/// `[[bin]]`-private — so the *"one outermost layer over every route"* property
/// holds by construction for the bin (one wrapper call at step 14b) and is
/// licensed by a source-text sweep over the bin.
///
/// **Fallible, and the `Err` is a DEFENSIVE GUARD** (`AUTH-R2-1`/`AUTH-R4-1`):
/// `Err(TransportAuthError::UnusableToken)` on an unusable token, never a panic,
/// never an unwrapped passthrough and never a partially-wrapped router. The
/// guard re-validates the token through the seam's own constructor, so the
/// wrapper refuses rather than wrapping a declaration that is not a usable
/// token — and it is **unreachable by construction** on every landed path,
/// because every value that can reach it was built by that same constructor. It
/// exists so the **type system forbids** handing the layer an unusable token.
/// There is **no** third outcome and no OFF switch: a router that is not passed
/// here is simply not wrapped.
pub fn wrap_with_transport_auth(
    app: axum::Router,
    token: AuthToken,
) -> Result<axum::Router, TransportAuthError> {
    let token = try_from_declared_bytes(&token.bytes)?;
    let layer = axum::middleware::from_fn_with_state(Arc::new(token), transport_auth_layer);
    Ok(app.layer(layer))
}
