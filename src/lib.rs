//! Gnosis — the production graph/vector engine of the Auspicion Suite.
//!
//! A pure backend to the Astrographer Electron shell: the document store, the
//! knowledge graph, fact/citation tracking, consistency enforcement, and the
//! RAG/agent-memory retrieval stack.
//!
//! The canonical behavior contract is `docs/specs/gnosis.md`; every module
//! below corresponds to a contract section and a TestWriter derives its red set
//! from that spec.

pub mod auth; // §AUTH — transport authentication (the per-boot token + the per-request layer)
pub mod consistency; // §4.4 consistency enforcement
pub mod facts; // §4.3 fact/citation tracking
pub mod graph; // §4.2 knowledge graph (subject-relation model, entity resolution)
pub mod ontology; // O1/O2 — the ontology registry: reserved built-ins + `GET /ontology` + type declarations
pub mod provider; // §7.2 P2 §9.5.6 — the provider request bound + the knob's pure resolver
pub mod relate; // relate-backed adapter (folded in from the former `gnosis-relate` package)
pub mod retrieval; // §4.5 RAG/agent-memory retrieval (query modes + vector fields)
pub mod server; // §7.2 P2 — pure server-side mapping fns (status / decode-outcome / routing)
pub mod store; // §4.1 document store (persistence, RAG store interface)
pub mod wire; // §7.2 F2 engine wire contract (codecs + validate + SSE + health + envelope)

// §7.2 F2 wire re-export surface (flat paths the shell / TestWriter reach).
pub use self::wire::codecs;
pub use self::wire::crud;
pub use self::wire::crud::{CrudMethod, CrudResponseError, CrudResult, CrudValidationFailure};
pub use self::wire::decode;
pub use self::wire::decode::{DecodeError, ValidationFailure};
pub use self::wire::envelope;
pub use self::wire::envelope::Envelope;
pub use self::wire::error; // crate-root `gnosis::error` (no collision exists)
                           // §A2 (`docs/specs/a2-override-routes-spec.md` §8.1 row 4) — the override /
                           // traversal-routes wire family, re-exported at the crate root beside the CRUD
                           // family: `OverrideMethod` (4 variants), `OVERRIDE_ENDPOINTS` (4 rows), the
                           // four request-args shapes, the request decoder and the token-carrying response
                           // codec. The four routes' `authorship` argument is a sibling of `caller` in
                           // `args`, so the family's decode rule (`absent`/`ill-typed`/unknown-token ⇒
                           // `invalid_envelope` at 400) is reachable as `gnosis::decode_override_request`.
pub use self::wire::graph::{
    decode_override_request, encode_override_error, encode_override_response_with_token,
    override_result_value, OverrideAuthorship, OverrideMethod, OverrideRequestArgs,
    OVERRIDE_ENDPOINTS,
};
// O2 (`docs/specs/ontology-surface-spec.md` §3.1 row 24) — the ontology
// declaration family's decoder, applied/no-op response codecs, error codec and
// method discriminator.
pub use self::wire::ontology::{
    decode_ontology_request, encode_ontology_applied, encode_ontology_error, encode_ontology_noop,
    ontology_result_value, AssignOntologyInstanceArgs, DeclareOntologyConstraintArgs,
    DeclareOntologyPropertyArgs, DeclareOntologyTypeArgs, OntologyMethod, OntologyRequestArgs,
};
// §5.3 U2 — the shared `ragQuery` decode seam (LANDED; contract
// `docs/specs/p2-gnosis-server.md` §5.3–§5.5).
pub use self::wire::query::{
    decode_query_request, encode_result_checked, request_decode_code, request_decode_message,
    resolve_compression_mode, resolve_expand_mode, resolve_query_mode, QueryDecodeError, QueryPath,
    SseParams,
};
pub use self::wire::sse;
pub use self::wire::status;
pub use self::wire::status::HealthReport;

// §7.2 P2 — the pure server-side mapping fns (re-exported so the TestWriter
// reaches them as `gnosis::server_status` etc.).
pub use self::server::{request_decode_status, route_bijection, server_status};

// ---------------------------------------------------------------------------
// §7.2 P2 §9.5.2 U3 — the boot-wiring seam (`P-IM-9`, strat:boot-flag-honesty).
// ---------------------------------------------------------------------------
//
// **LANDED (U3).** The spec pins the lib-visible seam so the boot lifecycle's
// flag obligation can be asserted without reaching the `[[bin]]` target:
//
// > `boot_wiring(provider: BootProvider) -> (EngineState, EngineSubsystems)`
// > where `BootProvider ∈ {Absent, Unreachable, Reachable(Arc<dyn EmbeddingProvider>)}`
//
// Contract (docs/specs/p2-gnosis-server.md §9.5.2 `P-IM-9`, §9.5.4's coverage
// note; docs/specs/engine-wire-contract.md §9.1):
//   * `Absent`      ⇒ `(EngineState::Unavailable, …)`
//   * `Unreachable` ⇒ `(EngineState::Degraded, …)`
//   * `Reachable(_)`⇒ `(EngineState::Ready, …)`
//   * in all three: `store`/`graph`/`lexical` `true`, `reranker` `false`, and
//     `vector == embedding == (a provider was wired)` — **D-3** made the vector
//     flag the provider-wired capability, exactly as the relate adapter reports
//     it; there is no index-presence/freshness term and no derived snapshot;
//   * **the second element is the DERIVED vector, not a mask the boot writes**
//     (BLOCKING item 4 of the second remand): the boot applies **only** the
//     returned `EngineState` plus its own wiring (`set_engine_state` and
//     `set_embedding_provider` only in the `Reachable` case) and **never** calls
//     `set_subsystems`; the returned `EngineSubsystems` exists as the
//     **assertion surface** that a lib test compares against the store's own
//     independent read (`get_engine_status().subsystems`). U8: the legacy
//     `install_vector_index` the sentence used to name retired with the
//     derived index — the relate adapter's ANN is the graph's own.

/// §7.2 P2 §9.5.2 U3 — what the boot's provider probe found (`P-IM-9`).
pub enum BootProvider {
    /// No provider configured at all (no env var): the boot wires none.
    Absent,
    /// A provider is configured but its availability probe failed.
    Unreachable,
    /// A provider is configured and reachable: the boot wires it.
    Reachable(std::sync::Arc<dyn EmbeddingProvider>),
}

/// §7.2 P2 §9.5.2 U3 — the boot's wiring, as a pure function of what was wired
/// (`P-IM-9`): the returned `EngineState` is what the boot applies, and the
/// returned `EngineSubsystems` is the **derived** flag vector (written nowhere —
/// the assertion surface only).
///
/// A pure function of its input: it consults **no** live network (the boot has
/// already probed the provider) and derives the flags from the same capability
/// predicates `get_engine_status` uses (§9.5.2's flag table, **D-3**-amended):
/// `store`/`graph`/`lexical` always `true`, `reranker` always `false`, and
/// `vector == embedding == (a provider was wired)` — i.e. `Reachable(_)` only.
pub fn boot_wiring(provider: BootProvider) -> (EngineState, EngineSubsystems) {
    let (state, embedding) = match provider {
        BootProvider::Absent => (EngineState::Unavailable, false),
        BootProvider::Unreachable => (EngineState::Degraded, false),
        BootProvider::Reachable(_) => (EngineState::Ready, true),
    };
    (
        state,
        EngineSubsystems {
            store: true,
            graph: true,
            lexical: true,
            vector: embedding,
            embedding,
            reranker: false,
        },
    )
}

// ---------------------------------------------------------------------------
// U13b / R-3, `P-SM-16` — the provider-capability probe (`P-TP-14`'s positive
// control), the same lib-visible-seam precedent as `boot_wiring`.
// ---------------------------------------------------------------------------
//
// **The contract** (`docs/specs/provider-capability-spec.md` §2 R-3): a boot may
// not claim a usable vector leg until the wired provider has demonstrated that
// it **discriminates**. The demonstration is one pure function over **exactly
// two** provider calls on the fixed pair below — no store, no state, no I/O
// beyond the provider, and the two vectors are transient (computed, compared,
// dropped; no second store, no persisted capability artifact).
//
// It runs **only** on a durable boot, where the width was measured from the
// provider (the in-memory boot's zero-embed budget is untouched, C-4).

/// U13b / R-3 — the fixed probe pair: semantically maximally distant, so a real
/// model's cosine margin is large and a constant provider collapses to `1.0`.
pub const CAPABILITY_PROBE_A: &str = "a cat sat on a warm windowsill";
/// U13b / R-3 — the second probe (see [`CAPABILITY_PROBE_A`]).
pub const CAPABILITY_PROBE_B: &str = "quantum chromodynamics lattice gauge theory";

/// U13b / R-3 — the capability-failure classes. Exactly the predicate's
/// disjuncts: a width mismatch, an empty answer, a zero norm, or two distinct
/// inputs collapsing to one direction. An embed failure (the provider stops
/// answering mid-probe) is `Empty`: the provider produced no usable vector, the
/// same capability failure as a zero-length answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderCapability {
    Usable,
    WrongWidth { expected: usize, got: usize },
    Empty,
    ZeroNorm,
    NonDiscriminating,
}

/// U13b / R-3 — `discriminates(provider, width)`: **exactly two** embeds of
/// [`CAPABILITY_PROBE_A`]/[`CAPABILITY_PROBE_B`], then the predicate
/// `len == width ∧ finite ∧ ‖v‖ > 0 ∧ cos(vA, vB) < 1 − 1e-6`.
pub async fn provider_capability(
    provider: &dyn EmbeddingProvider,
    width: usize,
) -> ProviderCapability {
    let va = match provider.embed(CAPABILITY_PROBE_A).await {
        Ok(v) => v,
        Err(_) => return ProviderCapability::Empty,
    };
    let vb = match provider.embed(CAPABILITY_PROBE_B).await {
        Ok(v) => v,
        Err(_) => return ProviderCapability::Empty,
    };
    for (expected, got) in [(width, va.len()), (width, vb.len())] {
        if got != expected {
            return ProviderCapability::WrongWidth { expected, got };
        }
    }
    // Any non-finite coordinate is a capability failure (R-2's finite arm).
    if va.iter().chain(vb.iter()).any(|v| !v.is_finite()) {
        return ProviderCapability::Empty;
    }
    let norm2 = |v: &[f32]| -> f64 { v.iter().map(|x| (*x as f64) * (*x as f64)).sum() };
    let (na, nb) = (norm2(&va), norm2(&vb));
    if na == 0.0 || nb == 0.0 || !na.is_finite() || !nb.is_finite() {
        return ProviderCapability::ZeroNorm;
    }
    let dot: f64 = va
        .iter()
        .zip(vb.iter())
        .map(|(a, b)| (*a as f64) * (*b as f64))
        .sum();
    let cos = dot / (na.sqrt() * nb.sqrt());
    if cos >= 1.0 - 1e-6 {
        return ProviderCapability::NonDiscriminating;
    }
    ProviderCapability::Usable
}

// §4.5.3 retrieval-stack pure helpers (RRF fusion, §4.5.3 — k=60, EXACT rule).
pub use self::retrieval::{rrf_fuse, RRF_K};

// §7.8 F6 — the four pure deterministic RAG-evaluation metric fns (re-exported
// so the TestWriter reaches them as `gnosis::contextual_precision` etc.).
pub use self::retrieval::{contextual_precision, contextual_recall, mrr_at_k, ndcg_at_k};

// §4.1 document-store public API surface (re-exported for the shell / tests).
// U8 (`relate-cutover-spec.md` §20): the legacy engine's `build_vector_index`
// and its `shards` internals retired with the engine; the types below are the
// shared contract the relate adapter and the wire layers both speak.
//
// **A1** — the three authorship-provenance types (`Authorship`, `Authority`,
// `AuthorshipSource`) join this re-export set: they are the carriers' payload,
// the order rule's only comparable type and the attribution dimension, and the
// whole red set reaches them as `gnosis::Authorship` / `gnosis::Authority` /
// `gnosis::AuthorshipSource`. The read accessor (`entity_canonical_authorship`)
// is a `RagStore` method and needs no separate re-export.
pub use self::store::{
    Alias, Attestation, AttestationCoordinate, Authority, Authorship, AuthorshipSource, BlockedBy,
    CandidateFact, Community, CommunityContext, CommunityId, CommunityState, CompressionMode,
    ConsistencyReferenceReport, CreateDocumentRequest, CursorRetention, DeclareCommunityOptions,
    DocState, Document, DocumentId, DocumentList, DocumentSummary, Edge, EdgeIdRef, EdgeKind,
    EmbeddingProvider, EngineState, EngineStatus, EngineSubsystems, EntityPair, ExpandMode, Fact,
    FactList, FirstPassOptions, GetTriplesFilter, Graph, GraphTraceStep, HybridTrace,
    ListDocumentsFilter, ListFactsFilter, MergeFactsOptions, MultiQueryOptions, Node, NodeId,
    NodeKind, ProfileSummary, ProposalOutcome, QueryAuditEntry, QueryAuditFilters, QueryMode,
    QueryTriplesOptions, RagChunk, RagParent, RagQueryOptions, RagResult, RagResultItem, RagStore,
    RagStream, RagTrace, ReferenceState, Rejection, ResolutionResult, ResolveEntitiesOptions,
    ResolveOptions, ResolvedFact, Source, StoreError, SubTaskDagOptions, TraceDescriptor, Triple,
    TripleDirection, TriplePattern, UpdateDocumentRequest, UpdateFactRequest, Wiki, WikiId,
};

// §5 U4 (`relate-cutover-spec.md`) — **the crate-root flip.** `gnosis::Store` is
// the relate-backed adapter (`PortStore`); U8 retired the legacy in-memory/durable
// engine that used to stand beside it. `PortStore` and `RelateStore` stay
// reachable through `gnosis::relate`.
//
// The witness that the alias really is an `RagStore` implementation lives in
// `tests/u4_crate_root_witness.rs` (a compile-time bound plus a construction
// smoke), so no test target has to infer it from the import path alone.
pub use self::relate::PortStore as Store;

// §7.2 P2 §9.5.6 surface #6 + `(R1)`/`(R2)` — the provider request bound, the
// knob's pure resolver and the client construction seam, re-exported at the
// crate root so a `cargo test` target reaches them as `gnosis::provider_client`,
// `gnosis::resolve_provider_timeout` and `gnosis::PROVIDER_REQUEST_TIMEOUT` (the
// same F11 lib-seam precedent `boot_wiring`/`build_vector_index` follow for
// `[[bin]]`-only obligations). The engine lib takes **no** new dependency:
// `reqwest` is already its dependency and the items are total, side-effect-free
// constructions.
pub use self::provider::{provider_client, resolve_provider_timeout, PROVIDER_REQUEST_TIMEOUT};

// §7.2 U4 §2.1 — the pure cursor discriminator, re-exported at the crate root
// beside the closed `CursorRetention` enum (the `boot_wiring` F11
// lib-visible-seam precedent): `docs/specs/u4-cursor-paged-reads.md` §2.1.
pub use self::store::classify_cursor;

// U8 (`relate-cutover-spec.md` §20) — the D-D1 durable store's lib-visible
// surface (`open_store`, `StoreConfig`, the open taxonomy) retired with the
// legacy engine. `gnosis::Store` is the relate adapter, whose own durable mode
// (`Store::open_path`) is the one durable constructor.

// §AUTH (`docs/specs/engine-transport-auth-spec.md` §4.4 / §6.1 row 1) — the
// transport-authentication seam, re-exported at the crate root under the same
// F11 lib-visible-seam precedent `boot_wiring`/`build_vector_index`/
// `provider_client` follow for `[[bin]]`-only obligations:
//
//   * `AuthToken` — the opaque per-boot secret (no `Debug`/`Display`/`Clone`/
//     `serde`/byte-slice surface, §7.4);
//   * `try_from_declared_bytes` — the fallible constructor; its `Err` is
//     trigger 1's drivable home and it is the input path that makes an unusable
//     declaration constructible from a `cargo test` target;
//   * `generate_declared_secret` — the OS-CSPRNG generation, `src/auth.rs`'s
//     only generation site (its `Err` is trigger 3);
//   * `write_secret_line` — the one-line hand-over frame's writer, whose error
//     channel is the writer's own `std::io::Error` (trigger 2);
//   * `wrap_with_transport_auth` — the ONE wrapper entry point: it wraps an
//     ALREADY-BUILT `axum::Router` in the one outermost per-request layer, so no
//     lib item needs to assemble the bin's route set (the bin's handlers are
//     `[[bin]]`-private). Its `Err` is a retained defensive guard, unreachable
//     by construction;
//   * `TransportAuthError` — the seam's one error type, the signature half of
//     the three fallible items above (one unit variant per refusal class).
//
// The lib's DEFAULT is auth-OFF and that default IS the default path: a router
// assembled without calling the wrapper is not wrapped, and there is no OFF
// entry point and no OFF switch. Nothing here reads the process environment and
// nothing here adds a configuration read.
pub use self::auth::{
    generate_declared_secret, try_from_declared_bytes, wrap_with_transport_auth, write_secret_line,
    AuthToken, TransportAuthError,
};
