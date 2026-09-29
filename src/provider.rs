//! §7.2 P2 §9.5.6 surface #6 + `(R1)`/`(R2)` — the **provider request bound**
//! and the knob's pure resolver: the two lib-visible seams a `[[bin]]`-only
//! obligation needs so it stays assertable from `cargo test`
//! (`boot_wiring`/`build_boot_vector_index` are the F11 precedent).
//!
//! Nothing here reads configuration, the environment, the network or the store:
//! [`resolve_provider_timeout`] is a pure, total `Option<&str> → Duration`
//! function, [`PROVIDER_REQUEST_TIMEOUT`] is the fail-closed default, and
//! [`provider_client`] is the single construction seam the transport host uses
//! for **both** of its provider calls (the `/api/tags` probe and `/api/embed`).

use std::time::Duration;

/// §7.2 P2 §9.5.6 `(R2)`/`P-TP-6` — the provider client's fail-closed default
/// request bound: **30 s**. It is the value an unset/absent
/// `GNOSIS_SERVER_OLLAMA_TIMEOUT_MS` resolves to, and the value every invalid or
/// out-of-band spelling falls back to (never fail-open to a longer bound).
pub const PROVIDER_REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// The knob's honoured band, in milliseconds — **inclusive**: `1..=600_000`.
const PROVIDER_TIMEOUT_BOUNDS: std::ops::RangeInclusive<u64> = 1..=600_000;

/// §7.2 P2 §9.5.6 `(R1)`/`(R2)` — the provider-request-timeout knob's **pure
/// resolver**: the raw configuration value in, the resolved [`Duration`] out.
///
/// | input | returns |
/// | --- | --- |
/// | `None` (the variable unset/absent) | [`PROVIDER_REQUEST_TIMEOUT`] |
/// | `Some(s)`, `s` = one or more ASCII decimal digits, `1 ≤ n ≤ 600_000` | `Duration::from_millis(n)` |
/// | `Some(s)` whose parse fails (empty, `-5`, `abc`, `30s`, `1.5`, `0x1E`, whitespace, a leading `+`) | [`PROVIDER_REQUEST_TIMEOUT`] |
/// | `Some(s)` that parses but is out of band (`0`, `600_001`, `u64::MAX`) | [`PROVIDER_REQUEST_TIMEOUT`] |
///
/// The accepted form is exactly non-empty ASCII `[0-9]+`: a leading `+` is
/// rejected by that rule (even though `u64::from_str` accepts one), whitespace is
/// never trimmed, and no radix prefix is admitted.
///
/// **Total and pure:** it takes the raw string, never the environment — no
/// `std::env` call, no I/O, no locking, no state — it returns on every
/// `Option<&str>` input, and it never panics (both branches are infallible
/// `Duration` constructors).
pub fn resolve_provider_timeout(raw: Option<&str>) -> Duration {
    let millis = raw
        .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|n| PROVIDER_TIMEOUT_BOUNDS.contains(n));
    match millis {
        Some(n) => Duration::from_millis(n),
        None => PROVIDER_REQUEST_TIMEOUT,
    }
}

/// §7.2 P2 §9.5.6 surface #6 — the provider-client construction seam: one
/// `reqwest::Client` carrying the resolved request bound, built by the transport
/// host for the probe (`GET /api/tags`) and every embedding (`POST /api/embed`)
/// alike. A transport timeout on it renders as the **existing** FS-13 outcome
/// (`StoreError::EmbeddingUnavailable` ⇒ 503 `embedding_unavailable`) — no new
/// variant, code or §11 row.
pub fn provider_client(timeout: Duration) -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(timeout)
        .build()
        .expect("the provider client builds")
}
