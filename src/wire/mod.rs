//! §7.2 F2 — Engine wire contract (`src/wire/`).
//!
//! Mechanism-agnostic codecs + validation + single-event SSE + health +
//! versioned envelope layer for the Astrographrer-shell → Gnosis-engine proxy
//! seam. Contract: `docs/specs/engine-wire-contract.md` (GREEN — 360 tests).

pub mod batch;
pub mod codecs;
pub mod crud;
pub mod decode;
pub mod envelope;
pub mod error;
// §A2 (`docs/specs/a2-override-routes-spec.md` §8.1 row 4) — the override /
// traversal-routes family: a NEW module beside `crud.rs` carrying the four
// `OverrideMethod` variants, `OVERRIDE_ENDPOINTS` (4 rows), the four
// request-args shapes and the token-carrying response codec. It is a
// **separate family** from `CrudMethod` (§3.1): `ENGINE_ENDPOINTS` stays 11 and
// no `CrudMethod` variant is added.
pub mod graph;
// O2 (`docs/specs/ontology-surface-spec.md` §3.1 row 24) — the ontology
// declaration family: `declareOntologyType` (one method), its camelCase args,
// the applied/no-op envelope codecs and the error codec. A separate family from
// `CrudMethod`/`OverrideMethod`: `ENGINE_ENDPOINTS` stays 11.
pub mod ontology;
// §7.2 P2 U2 — the shared `ragQuery` decode seam (RED-stage stub).
pub mod query;
// `WIKI-COMPILATION-SETTINGS` — the opaque per-wiki settings record family's
// two mutating methods, its args (both CLOSED), the applied/no-op/error codecs.
// A separate family: `ENGINE_ENDPOINTS` stays 11, the §11 table stays 24.
pub mod settings;
pub mod should;
pub mod sse;
pub mod status;

pub use self::batch::{
    batch_cursor, cited_documents, decode_batch_request, encode_batch_dry_run,
    encode_batch_failure, encode_batch_success, BatchRequest, BatchRequestError, BATCH_ENDPOINT,
    BATCH_METHODS, MAX_BATCH_BODY_BYTES, MAX_BATCH_OPERATIONS,
};
pub use self::crud::{CrudMethod, CrudResponseError, CrudResult, CrudValidationFailure};
pub use self::decode::{DecodeError, ValidationFailure};
pub use self::envelope::Envelope;
pub use self::graph::{
    decode_override_request, encode_override_error, encode_override_response_with_token,
    override_result_value, OverrideAuthorship, OverrideMethod, OverrideRequestArgs,
    OVERRIDE_ENDPOINTS,
};
// O2 (`docs/specs/ontology-surface-spec.md` §3.1 row 24) — the ontology
// declaration family's decoder, applied/no-op response codecs, error codec and
// method discriminator.
pub use self::ontology::{
    decode_ontology_request, encode_ontology_applied, encode_ontology_error, encode_ontology_noop,
    ontology_result_value, AssignOntologyInstanceArgs, DeclareOntologyPropertyArgs,
    DeclareOntologyTypeArgs, OntologyMethod, OntologyRequestArgs,
};
pub use self::query::{
    decode_query_request, encode_result_checked, request_decode_code, request_decode_message,
    resolve_compression_mode, resolve_expand_mode, resolve_query_mode, QueryDecodeError, QueryPath,
    SseParams,
};
// `ONTOLOGY-SHOULD-HAVE` unit 1 — the rule/waiver record family's decoder, the
// applied/no-op/error envelope codecs and its method discriminator. A separate
// family: `ENGINE_ENDPOINTS` stays 11 and `BATCH_METHODS` stays 8.
pub use self::should::{
    decode_should_request, encode_should_applied, encode_should_error, encode_should_noop,
    should_refusal, should_result_value, DeclareRuleArgs, DeclareWaiverArgs, RetireRuleArgs,
    RetireWaiverArgs, ShouldMethod, ShouldRequestArgs,
};
// `WIKI-COMPILATION-SETTINGS` — the settings record family's decoder, the
// applied/no-op/error envelope codecs and its method discriminator.
pub use self::settings::{
    closed_args_violation, decode_settings_request, encode_settings_applied, encode_settings_error,
    encode_settings_noop, settings_result_value, DeclareWikiSettingArgs, RetireWikiSettingArgs,
    SettingsMethod, SettingsRequestArgs, DECLARE_SETTING_ARGS, RETIRE_SETTING_ARGS,
};
pub use self::status::HealthReport;
