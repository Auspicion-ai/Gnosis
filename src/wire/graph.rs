//! §`A2` — the **override / traversal routes** wire contract (`src/wire/graph.rs`).
//!
//! The four manual-override surfaces of `gnosis.md` §4.2.8.1/§4.2.9.2
//! (`declareCommunity`, `updateCommunitySummary`, `resolveEntities`,
//! `mergeFacts`) reach the wire here, as a **NEW family** — never a
//! `CrudMethod` variant and never an `ENGINE_ENDPOINTS` row (§3.1): the typed
//! discriminator is [`OverrideMethod`] (`4` variants, camelCase `"method"`
//! tokens) and the endpoint constant is [`OVERRIDE_ENDPOINTS`] (`4` rows,
//! `(path, method)`-shaped to mirror P1a's table).
//!
//! Contract: `docs/specs/a2-override-routes-spec.md` §2.2/§3.
//!
//! ## The three rules this module exists to carry
//!
//! 1. **`authorship` is REQUIRED and positional** (§3.2): every request's `args`
//!    carry `caller` **and** an `authorship` `{source, authority}` object, and
//!    each is decoded by `serde_json::from_value::<…Args>` — so an absent,
//!    wrongly-typed or unknown-token `authorship` (or a missing `caller`) fails
//!    **inside** `from_value` and renders `DecodeError::InvalidEnvelope` ⇒
//!    transport **400 `invalid_envelope`** through the landed
//!    `request_decode_code` path. `invalid_json` is reserved for a body that is
//!    not parseable JSON at all. The engine therefore never sees a defaulted
//!    provenance: there is no `Option`-typed and no `#[serde(default)]` field.
//! 2. **The response is the token-carrying envelope** (§3.4 note 1a): all four
//!    routes are mutating, so each renders
//!    `{"method", "resultVersion": 2, "result", "commitToken"}` — the landed
//!    `encode_crud_response_with_token` payload shape
//!    (`src/wire/crud.rs:487-514`, `RESULT_VERSION_TOKENED = 2`), with the
//!    override family's own `method` token. The token is the decimal rendering
//!    of the `seq` the route's **checked operation returned**; this module never
//!    reads the store (§3.4 note 1a(i)).
//! 3. **`resolveEntities`' body carries a fourth `authorship` key** (§3.4
//!    note 1): the store's `ResolutionResult` stays the byte-frozen tri-field
//!    type, and the wire body is the tri-field body **plus** the `Authorship`
//!    the operation recorded for the canonical.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::store::{
    Authority, Authorship, AuthorshipSource, Community, CommunityId, DocumentId, Fact, NodeId,
    ResolutionResult, StoreError, WikiId,
};
use crate::wire::crud::RESULT_VERSION_TOKENED;
use crate::wire::decode::DecodeError;
use crate::wire::envelope::{Envelope, CURRENT_SCHEMA_VERSION, ID_FORMAT_OPAQUE_STRING_V1};

// ---------------------------------------------------------------------------
// The typed discriminator (§3.1)
// ---------------------------------------------------------------------------

/// **`A2` §3.1** — the typed override-method discriminator: the four
/// manual-override surfaces, with the camelCase `"method"` tokens as written.
/// A **separate family** from [`crate::wire::crud::CrudMethod`]: adding these
/// four to the CRUD enum would redden the nine `ENGINE_ENDPOINTS == 11` sites
/// and reclassify the four non-CRUD paths as CRUD paths inside
/// `route_bijection_crud_paths_equal_engine_endpoints`' filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OverrideMethod {
    /// `declareCommunity` (§4.2.8.2) — `POST /graph/communities`.
    DeclareCommunity,
    /// `updateCommunitySummary` (§4.2.8.2) — `POST /graph/communities/:id/summary`.
    UpdateCommunitySummary,
    /// `resolveEntities` (§4.2.9.1) — `POST /graph/entities/resolve`.
    ResolveEntities,
    /// `mergeFacts` (§4.2.9.1) — `POST /graph/facts/merge`.
    MergeFacts,
}

impl OverrideMethod {
    /// The camelCase wire `"method"` value (§2.2's table, as written).
    pub fn method_str(&self) -> &'static str {
        use OverrideMethod::*;
        match self {
            DeclareCommunity => "declareCommunity",
            UpdateCommunitySummary => "updateCommunitySummary",
            ResolveEntities => "resolveEntities",
            MergeFacts => "mergeFacts",
        }
    }

    /// Reverse lookup of the camelCase wire `"method"` value → the variant.
    /// An unrecognized token is the family's `UnknownMethod` (transport 422),
    /// exactly as the CRUD family's reverse lookup is (§3.5 item 3).
    pub fn from_str_token(s: &str) -> Option<OverrideMethod> {
        use OverrideMethod::*;
        Some(match s {
            "declareCommunity" => DeclareCommunity,
            "updateCommunitySummary" => UpdateCommunitySummary,
            "resolveEntities" => ResolveEntities,
            "mergeFacts" => MergeFacts,
            _ => return None,
        })
    }
}

/// The four override endpoint `(path, method)` rows — the family's own table,
/// `(path, method)`-shaped to mirror P1a's [`crate::wire::crud::ENGINE_ENDPOINTS`]
/// (§3.1). Every path is **`POST`-only** (§13.1 `P-IM-38`'s per-row wrong-verb
/// rule: an override row answers **405** on a wrong verb, never 400 and never
/// 404), and none of them is an `ENGINE_ENDPOINTS` path (§2.2 note 1).
pub const OVERRIDE_ENDPOINTS: &[(&str, OverrideMethod)] = &[
    ("POST /graph/communities", OverrideMethod::DeclareCommunity),
    (
        "POST /graph/communities/:id/summary",
        OverrideMethod::UpdateCommunitySummary,
    ),
    (
        "POST /graph/entities/resolve",
        OverrideMethod::ResolveEntities,
    ),
    ("POST /graph/facts/merge", OverrideMethod::MergeFacts),
];

/// §2.2's single parameterised override path (the `:id` segment binds the
/// `graph/communities/:id/summary` shape only).
pub const ENDPOINT_DECLARE_COMMUNITY: &str = "POST /graph/communities";
pub const ENDPOINT_UPDATE_COMMUNITY_SUMMARY: &str = "POST /graph/communities/:id/summary";
pub const ENDPOINT_RESOLVE_ENTITIES: &str = "POST /graph/entities/resolve";
pub const ENDPOINT_MERGE_FACTS: &str = "POST /graph/facts/merge";

// ---------------------------------------------------------------------------
// The request-args shapes (§3.2)
// ---------------------------------------------------------------------------

/// The family's one wire `authorship` shape (§3.2 item 1): `A1`'s two types'
/// **verbatim** serde spellings (§3.3's token table), no rename and no default.
/// It is decoded **outside** the `Option`/`default` omission path: a missing or
/// wrongly-typed `authorship` cannot mint a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub struct OverrideAuthorship {
    pub source: AuthorshipSource,
    pub authority: Authority,
}

impl From<OverrideAuthorship> for Authorship {
    fn from(a: OverrideAuthorship) -> Authorship {
        Authorship {
            source: a.source,
            authority: a.authority,
        }
    }
}

/// `declareCommunity`'s args (§2.2 row 1): `nodeIds`, `summary`, `wikiId` and
/// the REQUIRED `caller` + `authorship`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DeclareCommunityArgs {
    /// The shell's credential-shaped identity. Required on every mutating
    /// route (§3.6); the engine discards it after the decode layer.
    pub caller: String,
    /// The recorded provenance — REQUIRED, never defaulted (§3.2 item 2).
    pub authorship: OverrideAuthorship,
    #[serde(rename = "nodeIds")]
    pub node_ids: Vec<(DocumentId, NodeId)>,
    pub summary: String,
    #[serde(rename = "wikiId")]
    pub wiki_id: WikiId,
}

/// `updateCommunitySummary`'s args (§2.2 row 2). There is **no** `wikiId`
/// term: the surface reads no wiki (§3.7's per-route rows).
///
/// **§2.2 note 4 (SF-7 (R4)) — the identity source is `communityId`.** Where a
/// request's `args.communityId` and the path's `:id` segment disagree, the args
/// are authoritative and the `:id` segment is never read at all (the landed
/// `crud_handler` precedent: it takes no `Path` extractor). A mismatch is not a
/// new fail-state; the call is answered by the identity the args name.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct UpdateCommunitySummaryArgs {
    pub caller: String,
    pub authorship: OverrideAuthorship,
    #[serde(rename = "communityId")]
    pub community_id: CommunityId,
    pub summary: String,
}

/// `resolveEntities`' args (§2.2 row 3): `canonicalId` is the only optional
/// term, and its presence/absence is the branch §5.2's route-3 rows decide on.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ResolveEntitiesArgs {
    pub caller: String,
    pub authorship: OverrideAuthorship,
    #[serde(rename = "entityIds")]
    pub entity_ids: Vec<(DocumentId, NodeId)>,
    #[serde(rename = "canonicalId")]
    pub canonical_id: Option<(DocumentId, NodeId)>,
    #[serde(rename = "wikiId")]
    pub wiki_id: WikiId,
}

/// `mergeFacts`' args (§2.2 row 4).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MergeFactsArgs {
    pub caller: String,
    pub authorship: OverrideAuthorship,
    #[serde(rename = "factKeys")]
    pub fact_keys: Vec<String>,
    #[serde(rename = "canonicalKey")]
    pub canonical_key: String,
    #[serde(rename = "wikiId")]
    pub wiki_id: WikiId,
}

// ---------------------------------------------------------------------------
// ER-01W W1 — `createFact` (`POST /graph/facts`, route row 31)
// ---------------------------------------------------------------------------

/// **ER-01W W1** — the route's `payload.method` token. It is a **separate
/// discriminator** from [`OverrideMethod`]: `A2`'s family stays the four §2.2
/// rows (`OVERRIDE_ENDPOINTS`, 4), and this appended write carries its own
/// token, its own args shape and its own response encoder. The response body
/// reuses the landed token-carrying envelope shape (`resultVersion: 2`).
pub const CREATE_FACT_METHOD: &str = "createFact";

/// The route's path in `route_bijection()`'s spelling.
pub const ENDPOINT_CREATE_FACT: &str = "POST /graph/facts";

/// One citation in `createFact`'s args: the camelCase `{documentId, nodeId}`
/// pair (the read projection spells the stored pair snake_case).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CreateFactCitationArgs {
    #[serde(rename = "documentId")]
    pub document_id: DocumentId,
    #[serde(rename = "nodeId")]
    pub node_id: NodeId,
}

/// `createFact`'s args (ER-01W §3): `caller` and the A1 `authorship` are
/// REQUIRED (the A1/A2 precedent); `wikiId` and the home `documentId` are
/// required in v1; `citations` is the `{documentId, nodeId}` list the store's
/// create takes. **ER-02 W2** adds the optional `nodeId`: the fact's home node,
/// which must resolve inside `documentId` (the citation-miss `validation_error`)
/// — absent, the derived `fact-<factKey>` default stands.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CreateFactArgs {
    /// The shell's credential-shaped identity (decoded, then dropped).
    pub caller: String,
    /// The recorded provenance — REQUIRED, never defaulted (A1/A2 §3.2).
    pub authorship: OverrideAuthorship,
    #[serde(rename = "wikiId")]
    pub wiki_id: WikiId,
    #[serde(rename = "documentId")]
    pub document_id: DocumentId,
    /// **ER-02 W2 (C1)** — the optional home node inside `documentId`.
    #[serde(rename = "nodeId", default)]
    pub node_id: Option<NodeId>,
    #[serde(rename = "factKey")]
    pub fact_key: String,
    pub value: String,
    pub citations: Vec<CreateFactCitationArgs>,
}

impl CreateFactArgs {
    /// The store's `(DocumentId, NodeId)` citation pairs, in request order.
    pub fn citation_pairs(&self) -> Vec<(DocumentId, NodeId)> {
        self.citations
            .iter()
            .map(|c| (c.document_id.clone(), c.node_id.clone()))
            .collect()
    }
}

// ---------------------------------------------------------------------------
// ER-02 W3/W4 — `updateFact` (row 32) and `deleteFact` (row 33)
// ---------------------------------------------------------------------------

/// **ER-02 W3** — the update route's `payload.method` token
/// (`docs/specs/er-02-fact-lifecycle-review.md` §4 row 32). Like W1's
/// `createFact` it is its own discriminator with its own args shape and response
/// encoder; the A2 family (`OverrideMethod`, four rows) is unmoved.
pub const UPDATE_FACT_METHOD: &str = "updateFact";

/// The update route's path in `route_bijection()`'s spelling.
pub const ENDPOINT_UPDATE_FACT: &str = "POST /graph/facts/:fact_key/update";

/// **ER-02 W4** — the delete route's `payload.method` token (§4 row 33).
pub const DELETE_FACT_METHOD: &str = "deleteFact";

/// The delete route's path in `route_bijection()`'s spelling.
pub const ENDPOINT_DELETE_FACT: &str = "POST /graph/facts/:fact_key/delete";

/// `updateFact`'s args (C2/C4): the register's rules are the contract — the key
/// is the **path** (never a body field, so it cannot be rewritten), `citations`
/// **replace** the stored array, `value` is non-empty, and `authorship` is
/// REQUIRED (A1/A2 §3.2). The optional decimal `precondition` is compared to the
/// fact's stored `last_seq`; a mismatch is 409 `conflict`.
///
/// **The one argument §4's shape needed (ER-02 W3, dated).** `wikiId` is
/// REQUIRED on this route and on the delete: the store's natural fact key is
/// `(wiki_id, fact_key)` (`P-SM-1`/`P-SM-2` — facts are wiki-scoped and the key
/// is unique **per wiki**), so a key-only route could not name one fact, and
/// resolving "the one match" would silently cross wikis. The sibling fact writes
/// (`createFact`, `mergeFacts`) carry `wikiId` for the same reason.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct UpdateFactArgs {
    /// The shell's credential-shaped identity (decoded, then dropped).
    pub caller: String,
    /// The recorded provenance — REQUIRED, never defaulted.
    pub authorship: OverrideAuthorship,
    /// The fact's wiki (the pair's other half; see the type note).
    #[serde(rename = "wikiId")]
    pub wiki_id: WikiId,
    pub value: String,
    pub citations: Vec<CreateFactCitationArgs>,
    /// **A3 (B2)** — the optional new home node. It must resolve inside the
    /// fact's **existing** home document (and therefore its wiki); a node of
    /// another document is `400 validation_error`. The document itself never
    /// moves. Absent, the stored home stands.
    #[serde(rename = "nodeId", default)]
    pub node_id: Option<NodeId>,
    /// **C4** — the decimal `commitToken` the caller last saw; absent, the write
    /// is unconditional.
    #[serde(default)]
    pub precondition: Option<String>,
}

impl UpdateFactArgs {
    /// The store's `(DocumentId, NodeId)` replacement citation list.
    pub fn citation_pairs(&self) -> Vec<(DocumentId, NodeId)> {
        self.citations
            .iter()
            .map(|c| (c.document_id.clone(), c.node_id.clone()))
            .collect()
    }

    /// The parsed `precondition` (a non-decimal value is `validation_error`).
    pub fn parsed_precondition(&self) -> Result<Option<u64>, StoreError> {
        parse_precondition(self.precondition.as_deref())
    }
}

/// `deleteFact`'s args (C3/C4): `caller` and the fact's `wikiId` are REQUIRED
/// (the same pair argument the update carries); the optional decimal
/// `precondition` is the same `last_seq` guard the update carries.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DeleteFactArgs {
    /// The shell's credential-shaped identity (decoded, then dropped).
    pub caller: String,
    /// The fact's wiki (the pair's other half; see [`UpdateFactArgs`]'s note).
    #[serde(rename = "wikiId")]
    pub wiki_id: WikiId,
    /// **C4** — the optional decimal precondition.
    #[serde(default)]
    pub precondition: Option<String>,
}

impl DeleteFactArgs {
    /// The parsed `precondition` (a non-decimal value is `validation_error`).
    pub fn parsed_precondition(&self) -> Result<Option<u64>, StoreError> {
        parse_precondition(self.precondition.as_deref())
    }
}

/// **C4** — the `approveFact` batch op's method token. It is **not** a route:
/// the op exists only inside `POST /batch` (the removal and the approval must
/// commit in one transaction), so there is no `ENDPOINT_*` row for it and
/// `route_bijection()` is unmoved.
pub const APPROVE_FACT_METHOD: &str = "approveFact";

/// `approveFact`'s args (`docs/specs/commit-batched-writes-review.md` §12
/// decision 2): `caller` and the A1 `authorship` are REQUIRED, `wikiId` +
/// `factKey` are the fact's pair (a batch has no path), and `reason` is the
/// operator's recorded justification. The coordinate is `replaces`:
///
/// ```text
/// "replaces": absent | null | "home"                 → the fact's home (default)
/// "replaces": { "citation": { "documentId": …, "nodeId": … } }  → one citation
/// ```
///
/// `replaces` is decoded separately (`src/wire/batch.rs`) so an ill-formed
/// value is a 400 at that op's index with a message naming the accepted shapes.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ApproveFactArgs {
    /// The operator identity the engine **records** (the attestation document's
    /// `author`) — it is not a policy input; the shell authorizes (A1).
    pub caller: String,
    /// The recorded provenance — REQUIRED, never defaulted.
    pub authorship: OverrideAuthorship,
    #[serde(rename = "wikiId")]
    pub wiki_id: WikiId,
    #[serde(rename = "factKey")]
    pub fact_key: String,
    pub reason: String,
}

/// A decimal `precondition` (the response's `commitToken` spelling) or
/// `None`. A non-decimal token is `validation_error` (400), never silently
/// dropped: a guard the engine cannot evaluate must not be treated as absent.
pub fn parse_precondition(raw: Option<&str>) -> Result<Option<u64>, StoreError> {
    match raw {
        None => Ok(None),
        Some(text) => {
            let value = text.trim().parse::<u64>().map_err(|_| {
                StoreError::ValidationError(
                    "precondition must be a decimal commit token".to_string(),
                )
            })?;
            // **L1 (B2)** — `0` is the lib-only-write sentinel, never a wire
            // token (the change counter starts at 1). Refusing it stops it from
            // matching `last_seq = 0` on a fact whose latest write has no feed
            // row. A non-decimal value stays the landed validation_error.
            if value == 0 {
                return Err(StoreError::ValidationError(
                    "precondition must be a positive commit token".to_string(),
                ));
            }
            Ok(Some(value))
        }
    }
}

/// The typed per-method request-args surface (§3.1). `caller` is decoded and
/// **dropped** here in the same shape the CRUD family uses (the engine takes no
/// `caller` parameter; §3.5 item 2).
#[derive(Debug, Clone, PartialEq)]
pub enum OverrideRequestArgs {
    DeclareCommunity {
        node_ids: Vec<(DocumentId, NodeId)>,
        summary: String,
        wiki_id: WikiId,
        authorship: Authorship,
    },
    UpdateCommunitySummary {
        community_id: CommunityId,
        summary: String,
        authorship: Authorship,
    },
    ResolveEntities {
        entity_ids: Vec<(DocumentId, NodeId)>,
        canonical_id: Option<(DocumentId, NodeId)>,
        wiki_id: WikiId,
        authorship: Authorship,
    },
    MergeFacts {
        fact_keys: Vec<String>,
        canonical_key: String,
        wiki_id: WikiId,
        authorship: Authorship,
    },
}

// ---------------------------------------------------------------------------
// Request codec (§3.1 items 2/3, §3.2)
// ---------------------------------------------------------------------------

/// Decode an override request envelope → `(method, args)`.
///
/// The `schemaVersion`/`idFormat` validation is the CRUD path's, in the CRUD
/// path's order (`UnsupportedSchemaVersion` first, then `UnknownIdFormat`, both
/// transport 400 — §3.1 item 2). The per-method `args` decode maps **every**
/// serde failure — an absent `caller`, an absent `authorship`, a non-object
/// `authorship`, an unknown `source`/`authority` token, a wrongly-typed field —
/// through the same one closure the CRUD family uses, so the outcome is
/// `DecodeError::InvalidEnvelope` ⇒ **400 `invalid_envelope`** (§3.2 item 2's
/// MUST-FIX 5 re-pinning), and never a defaulted provenance.
pub fn decode_override_request(
    env: &Envelope,
) -> Result<(OverrideMethod, OverrideRequestArgs), DecodeError> {
    if env.schema_version != CURRENT_SCHEMA_VERSION {
        return Err(DecodeError::UnsupportedSchemaVersion(env.schema_version));
    }
    if env.id_format != ID_FORMAT_OPAQUE_STRING_V1 {
        return Err(DecodeError::UnknownIdFormat(env.id_format.clone()));
    }
    let payload = env.payload.as_object().ok_or_else(|| {
        DecodeError::InvalidEnvelope("override request payload must be a JSON object".to_string())
    })?;
    let method_str = payload
        .get("method")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            DecodeError::InvalidEnvelope("override request missing string \"method\"".to_string())
        })?;
    let method = OverrideMethod::from_str_token(method_str)
        .ok_or_else(|| DecodeError::UnknownMethod(method_str.to_string()))?;
    let args = payload.get("args").ok_or_else(|| {
        DecodeError::InvalidEnvelope("override request missing \"args\"".to_string())
    })?;
    let args = decode_override_args(&method, args)?;
    Ok((method, args))
}

fn decode_override_args(
    method: &OverrideMethod,
    args: &Value,
) -> Result<OverrideRequestArgs, DecodeError> {
    use OverrideMethod::*;
    let invalid = |e: serde_json::Error| DecodeError::InvalidEnvelope(e.to_string());
    match method {
        DeclareCommunity => {
            let a: DeclareCommunityArgs = serde_json::from_value(args.clone()).map_err(invalid)?;
            Ok(OverrideRequestArgs::DeclareCommunity {
                node_ids: a.node_ids,
                summary: a.summary,
                wiki_id: a.wiki_id,
                authorship: a.authorship.into(),
            })
        }
        UpdateCommunitySummary => {
            let a: UpdateCommunitySummaryArgs =
                serde_json::from_value(args.clone()).map_err(invalid)?;
            Ok(OverrideRequestArgs::UpdateCommunitySummary {
                community_id: a.community_id,
                summary: a.summary,
                authorship: a.authorship.into(),
            })
        }
        ResolveEntities => {
            let a: ResolveEntitiesArgs = serde_json::from_value(args.clone()).map_err(invalid)?;
            Ok(OverrideRequestArgs::ResolveEntities {
                entity_ids: a.entity_ids,
                canonical_id: a.canonical_id,
                wiki_id: a.wiki_id,
                authorship: a.authorship.into(),
            })
        }
        MergeFacts => {
            let a: MergeFactsArgs = serde_json::from_value(args.clone()).map_err(invalid)?;
            Ok(OverrideRequestArgs::MergeFacts {
                fact_keys: a.fact_keys,
                canonical_key: a.canonical_key,
                wiki_id: a.wiki_id,
                authorship: a.authorship.into(),
            })
        }
    }
}

/// **ER-01W W1** — decode the `POST /graph/facts` request envelope.
///
/// The transport checks are the override decoder's, in the same order
/// (`schemaVersion`, then `idFormat`, both 400). The method token must be
/// [`CREATE_FACT_METHOD`]; any other token is the family precedent's
/// `UnknownMethod` (422), and a missing/non-string token is
/// `InvalidEnvelope` (400). Every `args` failure — an absent `caller`, an
/// absent or malformed `authorship`, an unknown `source`/`authority` token, a
/// missing `wikiId`/`documentId`/`factKey`/`value`/`citations`, a wrongly-typed
/// citation — is `InvalidEnvelope` (400 `invalid_envelope`). The authorship
/// type is the **same** `OverrideAuthorship` the A2 family decodes, so the A1
/// token table is not re-spelled.
pub fn decode_create_fact_request(env: &Envelope) -> Result<CreateFactArgs, DecodeError> {
    let args = decode_fact_action_args(env, CREATE_FACT_METHOD)?;
    serde_json::from_value(args).map_err(|e| DecodeError::InvalidEnvelope(e.to_string()))
}

/// **ER-02 W3** — decode the `POST /graph/facts/:fact_key/update` request
/// envelope: the same transport checks, the `updateFact` method token (any other
/// is the family's 422 `unknown_method`), and every `args` failure as 400
/// `invalid_envelope`. The fact key is **not** in the body: it is the path.
pub fn decode_update_fact_request(env: &Envelope) -> Result<UpdateFactArgs, DecodeError> {
    let args = decode_fact_action_args(env, UPDATE_FACT_METHOD)?;
    serde_json::from_value(args).map_err(|e| DecodeError::InvalidEnvelope(e.to_string()))
}

/// **ER-02 W4** — decode the `POST /graph/facts/:fact_key/delete` request
/// envelope (`deleteFact`): `caller` required, `precondition` optional.
pub fn decode_delete_fact_request(env: &Envelope) -> Result<DeleteFactArgs, DecodeError> {
    let args = decode_fact_action_args(env, DELETE_FACT_METHOD)?;
    serde_json::from_value(args).map_err(|e| DecodeError::InvalidEnvelope(e.to_string()))
}

/// **C4** — decode the `approveFact` batch op's args through a synthesized
/// envelope (the batch seam, exactly as the other fact ops). The transport
/// checks and the method token are the fact family's; every args failure — an
/// absent `caller`, an absent/malformed `authorship`, an unknown
/// `source`/`authority` token, a missing `wikiId`/`factKey`/`reason` — is the
/// same 400 `invalid_envelope` a single write's args refusal is. `replaces` is
/// deliberately not part of the serde body; `src/wire/batch.rs` decodes its
/// closed shape so an ill-formed value can name the accepted forms.
pub fn decode_approve_fact_request(env: &Envelope) -> Result<ApproveFactArgs, DecodeError> {
    let args = decode_fact_action_args(env, APPROVE_FACT_METHOD)?;
    serde_json::from_value(args).map_err(|e| DecodeError::InvalidEnvelope(e.to_string()))
}

/// The three fact-action routes' shared envelope half (ER-01W W1's decoder body,
/// generalised so the create/update/delete routes cannot drift): the CRUD
/// transport checks in the CRUD order, the route's own method token, then the
/// `args` value for the per-route serde decode.
fn decode_fact_action_args(env: &Envelope, method: &str) -> Result<Value, DecodeError> {
    if env.schema_version != CURRENT_SCHEMA_VERSION {
        return Err(DecodeError::UnsupportedSchemaVersion(env.schema_version));
    }
    if env.id_format != ID_FORMAT_OPAQUE_STRING_V1 {
        return Err(DecodeError::UnknownIdFormat(env.id_format.clone()));
    }
    let payload = env.payload.as_object().ok_or_else(|| {
        DecodeError::InvalidEnvelope(format!("{method} request payload must be a JSON object"))
    })?;
    let method_str = payload
        .get("method")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            DecodeError::InvalidEnvelope(format!("{method} request missing string \"method\""))
        })?;
    if method_str != method {
        return Err(DecodeError::UnknownMethod(method_str.to_string()));
    }
    payload
        .get("args")
        .cloned()
        .ok_or_else(|| DecodeError::InvalidEnvelope(format!("{method} request missing \"args\"")))
}

// ---------------------------------------------------------------------------
// Response bodies (§3.4)
// ---------------------------------------------------------------------------

/// The `Community` wire body: `{communityId, members, summary, wikiId,
/// authorship}` — the `A1`-landed store shape (`src/store/mod.rs:266-273`) with
/// the CRUD family's camelCase spelling of the two id fields.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CommunityWireBody {
    #[serde(rename = "communityId")]
    pub community_id: CommunityId,
    pub members: Vec<(DocumentId, NodeId)>,
    pub summary: String,
    #[serde(rename = "wikiId")]
    pub wiki_id: WikiId,
    pub authorship: Authorship,
}

impl From<&Community> for CommunityWireBody {
    fn from(c: &Community) -> CommunityWireBody {
        CommunityWireBody {
            community_id: c.community_id.clone(),
            members: c.members.clone(),
            summary: c.summary.clone(),
            wiki_id: c.wiki_id.clone(),
            authorship: c.authorship,
        }
    }
}

/// The `Fact` wire body: `{factKey, value, documentId, nodeId, updatedAt,
/// citations, authorship}` (§3.4 row 4).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FactWireBody {
    #[serde(rename = "factKey")]
    pub fact_key: String,
    pub value: String,
    #[serde(rename = "documentId")]
    pub document_id: DocumentId,
    #[serde(rename = "nodeId")]
    pub node_id: NodeId,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    pub citations: Vec<(DocumentId, NodeId)>,
    pub authorship: Authorship,
}

impl From<&Fact> for FactWireBody {
    fn from(f: &Fact) -> FactWireBody {
        FactWireBody {
            fact_key: f.fact_key.clone(),
            value: f.value.clone(),
            document_id: f.document_id.clone(),
            node_id: f.node_id.clone(),
            updated_at: f.updated_at.clone(),
            citations: f.citations.clone(),
            authorship: f.authorship,
        }
    }
}

/// The `ResolutionResult` **wire** body: the store's byte-frozen tri-field shape
/// **plus** the one required `authorship` key (§3.4 note 1's named divergence).
/// The store type itself gains nothing, and the recorded value arrives from the
/// checked operation's return — never from a route-layer read (§3.4 note 2).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResolutionResultWireBody {
    pub merged: Vec<crate::store::EntityPair>,
    pub aliases: Vec<crate::store::Alias>,
    #[serde(rename = "canonicalId")]
    pub canonical_id: (DocumentId, NodeId),
    pub authorship: Authorship,
}

impl From<(&ResolutionResult, &Authorship)> for ResolutionResultWireBody {
    fn from((r, recorded): (&ResolutionResult, &Authorship)) -> ResolutionResultWireBody {
        ResolutionResultWireBody {
            merged: r.merged.clone(),
            aliases: r.aliases.clone(),
            canonical_id: r.canonical_id.clone(),
            authorship: *recorded,
        }
    }
}

// ---------------------------------------------------------------------------
// Response codec (§3.4 note 1a)
// ---------------------------------------------------------------------------

/// **§3.4 note 1a** — the token-carrying override response: all four routes are
/// mutating, so the payload is the landed versioned mutating shape
/// `{"method", "resultVersion": RESULT_VERSION_TOKENED, "result",
/// "commitToken": "<u64 as a decimal string>"}` (the
/// `encode_crud_response_with_token` payload, `src/wire/crud.rs:487-514`) with
/// the override family's own `method` token. `result` is the route's §3.4 body.
///
/// The `token` is the `seq` the route's checked operation **returned** — this
/// entry point takes it as an argument precisely so no route layer has to read
/// `store.committed_seq()` (§3.4 note 1a(i)).
pub fn encode_override_response_with_token(
    method: OverrideMethod,
    result: Value,
    token: u64,
) -> Envelope {
    encode_token_response(method.method_str(), result, token)
}

/// The one payload shape the token-carrying mutating envelope has: the method
/// token, `resultVersion: RESULT_VERSION_TOKENED`, the result body and the
/// decimal-string token. Shared by the A2 family and ER-01W W1's `createFact`
/// so the two cannot drift.
fn encode_token_response(method: &str, result: Value, token: u64) -> Envelope {
    let payload = serde_json::json!({
        "method": method,
        "resultVersion": RESULT_VERSION_TOKENED,
        "result": result,
        "commitToken": token.to_string(),
    });
    Envelope::with_payload(payload)
}

/// **ER-01W W1** — the `createFact` success envelope: the same token-carrying
/// shape with the route's own `"createFact"` method token. The token is the
/// `seq` the store's `create_fact_changed` returned (the `:Change` row's own
/// cursor), never a store-head re-read.
pub fn encode_create_fact_response_with_token(result: Value, token: u64) -> Envelope {
    encode_token_response(CREATE_FACT_METHOD, result, token)
}

/// **ER-02 W3/W4** — the `updateFact`/`deleteFact` success envelope: the same
/// token-carrying shape with the route's own method token. The token is the
/// store's change-aware call's `seq` (the `:Change` row's own cursor).
pub fn encode_fact_action_response_with_token(method: &str, result: Value, token: u64) -> Envelope {
    encode_token_response(method, result, token)
}

/// **ER-02 W3/W4** — the `updateFact`/`deleteFact` refusal envelope: the same
/// `{method, error}` payload with the route's own token. A refusal never carries
/// a `commitToken`.
pub fn encode_fact_action_error(method: &str, err: crate::store::StoreError) -> Envelope {
    encode_method_error(method, err)
}

/// Build a §3.4 body [`Value`] from a serializable wire body. Infallible for the
/// four body types above (plain `Serialize` structs of scalars and frozen store
/// values).
pub fn override_result_value<T: Serialize>(body: &T) -> Value {
    serde_json::to_value(body).expect("an override wire body serializes")
}

/// Encode a `StoreError` into the family's error envelope (§3.5 item 3/§3.7):
/// the same `{method, error: {code, message}}` payload the CRUD family renders,
/// with the override family's own `method` token. The equality guard's refusal
/// therefore renders 400 `validation_error` through the **landed** §11 map — no
/// new variant, no new row, no new code.
pub fn encode_override_error<T: Into<crate::store::StoreError>>(
    method: OverrideMethod,
    err: T,
) -> Envelope {
    encode_method_error(method.method_str(), err.into())
}

/// The one `{method, error: {code, message}}` payload the two override-shaped
/// families render; the code is always `StoreError::wire_code()` (§11), so no
/// route invents one.
fn encode_method_error(method: &str, err: crate::store::StoreError) -> Envelope {
    let payload = serde_json::json!({
        "method": method,
        "error": {
            "code": err.wire_code(),
            "message": format!("{}", err),
        },
    });
    Envelope::with_payload(payload)
}

/// **ER-01W W1** — the `createFact` refusal envelope: the same
/// `{method, error}` payload with the route's own token. A refusal never
/// carries a `commitToken`.
pub fn encode_create_fact_error(err: crate::store::StoreError) -> Envelope {
    encode_method_error(CREATE_FACT_METHOD, err)
}
