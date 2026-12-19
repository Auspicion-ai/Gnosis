//! **C3** — the commit-batched-writes wire surface: `POST /batch`.
//!
//! Authority: `docs/specs/commit-batched-writes-review.md` §3 (semantics), §4
//! (the surface), §5 (tokens / feed / preconditions), §12 (the recorded
//! decisions) and `docs/specs/engine-wire-contract.md` §14.10 (the consumer
//! appendix). This module owns **only** the route's envelope, its op
//! allowlist/decode seam, the limits and the two response renderings; the
//! executor and the post-state validator are C1/C2's
//! ([`crate::relate::RelateStore::apply_batch`] /
//! [`crate::relate::RelateStore::validate_batch`]) and every op's mutation is
//! its landed single-write body.
//!
//! ## The request (§4)
//!
//! ```text
//! POST /batch
//! { schemaVersion: 1, idFormat: "opaque-string-v1",
//!   payload: { operations: [ { method, args }, … ], atomic: true, dryRun?: bool } }
//! ```
//!
//! `atomic` is `true` or absent (`false` is a **400 `validation_error`**: a
//! batch is atomic by construction, there is no non-atomic mode). `dryRun` is
//! optional and defaults to `false`. The limits are **100 operations** and a
//! **1 MiB request body**; beyond either is a 400 `validation_error` that names
//! the limit and the measured size.
//!
//! ## The op allowlist (§12 decision 4, + C4)
//!
//! The **eight** v1 methods — `createDocument`, `updateDocument`,
//! `deleteDocument`, `createFact`, `updateFact`, `deleteFact`,
//! `assignOntologyInstance` and (C4) `approveFact` — decoded through the
//! **existing** codecs: the CRUD envelope for the three document ops, the fact
//! decoders for the three fact ops (and the approval's args, which are a batch
//! op only — there is no approval route), the ontology instance decoder for the
//! annotation op. Ontology declarations/migrations are **not** members; any
//! other method token is a 400 at that op's index. There are no reads and no
//! wikis in a batch.
//!
//! `updateFact`/`deleteFact` take the fact key from their `args.factKey`: the
//! single-write routes carry it in the path, and a batch has no path, so the
//! same decoder reads the same args object and the key is taken from it (the
//! decoder itself ignores the sibling field). `approveFact` carries its key in
//! the args for the same reason and its `replaces` shape is decoded here (the
//! closed list is [`BATCH_METHODS`] below).
//!
//! ## The responses (§4/§5/§12.1)
//!
//! ```text
//! → 200 { results: [<per-op result>…], commitTokens: ["<seq>"…],
//!         cursor: "<last seq>", valid: true }
//! → 200 { valid: true, results: [<per-op result>…] }                  (dryRun)
//! → 4xx/409 { failedOp: <index>, error: { code, message }, applied: false }
//! ```
//!
//! Each `results[i]` is the **same body the corresponding single-write route
//! returns** (a document body; a deleted document's `null`; the E1 fact view; a
//! retired fact's E1 view; the ontology instance body). Each `commitTokens[i]`
//! is that op's own `:Change` row sequence — `0` for `assignOntologyInstance`,
//! which records no row — and `cursor` is the batch's high-water mark (the last
//! row's seq; a batch that wrote no row leaves it at the prior cursor).
//!
//! A refusal carries **no token**: the failing op's index, the §11 `{code,
//! message}` pair at the §11 status, and `applied` (`false` unless a post-commit
//! side effect failed after the graph transaction already landed).

use std::collections::{BTreeSet, HashMap};

use serde_json::{json, Value};

use crate::ontology::{parse_edge_key_wire, OntologyEntity, OntologyIdentity};
use crate::relate::{AttestationTarget, BatchOp, BatchOutcome, BatchResult};
use crate::store::{DocumentId, StoreError, UpdateFactRequest, WikiId};
use crate::wire::crud::{decode_crud_request, CrudMethod, CrudRequestArgs};
use crate::wire::decode::DecodeError;
use crate::wire::envelope::{Envelope, CURRENT_SCHEMA_VERSION, ID_FORMAT_OPAQUE_STRING_V1};
use crate::wire::graph::{
    decode_approve_fact_request, decode_create_fact_request, decode_delete_fact_request,
    decode_update_fact_request,
};
use crate::wire::ontology::{decode_ontology_request, OntologyRequestArgs};
use crate::Authorship;

/// The route's `route_bijection()` spelling (`docs/specs/commit-batched-writes-review.md`
/// §4; appended as the **34th** row).
pub const BATCH_ENDPOINT: &str = "POST /batch";

/// §12 decision 6 — the operation-count limit. A batch carries **at most 100**
/// operations; the 101st is a 400 `validation_error`.
pub const MAX_BATCH_OPERATIONS: usize = 100;

/// §12 decision 6 — the request-body limit: **1 MiB** of UTF-8 JSON. The check
/// is on the received body's byte length, before any decode.
pub const MAX_BATCH_BODY_BYTES: usize = 1024 * 1024;

/// §12 decision 4 — the v1 op allowlist, in the documented order. The list is
/// closed: ontology declarations/migrations and every read are absent by design.
/// **C4** appends `approveFact` (the fiat approval, §12 decision 2) as the
/// eighth member; it is a batch-only op — there is no approval route.
pub const BATCH_METHODS: [&str; 8] = [
    "createDocument",
    "updateDocument",
    "deleteDocument",
    "createFact",
    "updateFact",
    "deleteFact",
    "assignOntologyInstance",
    "approveFact",
];

/// A decoded batch request: the ordered typed operations plus the `dryRun`
/// flag (`false` when absent).
#[derive(Debug, Clone, PartialEq)]
pub struct BatchRequest {
    pub operations: Vec<BatchOp>,
    pub dry_run: bool,
}

/// A batch request refused **before execution** (the envelope, a limit, or one
/// op's decode). `failed_op` names the op index for a per-op failure; `None` is
/// a request-level failure rendered as the standard `{code,message}` body.
#[derive(Debug, Clone, PartialEq)]
pub struct BatchRequestError {
    pub failed_op: Option<usize>,
    pub code: &'static str,
    pub message: String,
    pub status: u16,
}

impl BatchRequestError {
    /// A request-level refusal (the envelope or a limit): the standard
    /// `{code,message}` body at `status` (always 400 here).
    fn request(code: &'static str, message: String) -> Self {
        Self {
            failed_op: None,
            code,
            message,
            status: 400,
        }
    }

    /// An op-level decode failure: 400 at that op's index. The batch surface
    /// pins **one** 400 code for every op-decode refusal (a malformed op, an
    /// unknown/disallowed method, a wrong-typed arg) so the transport's own
    /// `unknown_method`/422 row is not borrowed at a different status.
    fn op(index: usize, message: String) -> Self {
        Self {
            failed_op: Some(index),
            code: "invalid_envelope",
            message: format!("operation {index}: {message}"),
            status: 400,
        }
    }

    /// An op-level refusal raised by a **store** rule the decoder applies (an
    /// unknown ontology entity, a malformed edge key, `precondition: "0"`): the
    /// §11 code and status are the error's own.
    fn op_store(index: usize, error: StoreError) -> Self {
        let (status, code) =
            crate::server::server_status(&error).unwrap_or((400, "validation_error"));
        Self {
            failed_op: Some(index),
            code,
            message: format!("operation {index}: {error}"),
            status,
        }
    }

    /// The wire body: the failure shape for an op-level refusal, the standard
    /// transport body for a request-level one.
    pub fn to_value(&self) -> Value {
        encode_batch_failure(self.failed_op, self.code, &self.message, false)
    }
}

/// Decode a `POST /batch` body into the typed operations (§4/§12 decisions
/// 1/4/6). The outer envelope is the landed F2/CRUD seam; each op is decoded by
/// the decoder of the route it names.
pub fn decode_batch_request(body: &str) -> Result<BatchRequest, BatchRequestError> {
    if body.len() > MAX_BATCH_BODY_BYTES {
        return Err(BatchRequestError::request(
            "validation_error",
            format!(
                "a batch request carries at most {MAX_BATCH_BODY_BYTES} bytes of JSON; this one \
                 carries {}",
                body.len()
            ),
        ));
    }
    let env = Envelope::from_json(body).map_err(decode_request_error)?;
    if env.schema_version != CURRENT_SCHEMA_VERSION {
        return Err(decode_request_error(DecodeError::UnsupportedSchemaVersion(
            env.schema_version,
        )));
    }
    if env.id_format != ID_FORMAT_OPAQUE_STRING_V1 {
        return Err(decode_request_error(DecodeError::UnknownIdFormat(
            env.id_format.clone(),
        )));
    }
    let payload = env.payload.as_object().ok_or_else(|| {
        BatchRequestError::request(
            "invalid_envelope",
            "batch payload must be a JSON object".to_string(),
        )
    })?;
    match payload.get("atomic") {
        None => {}
        Some(Value::Bool(true)) => {}
        Some(Value::Bool(false)) => {
            return Err(BatchRequestError::request(
                "validation_error",
                "a batch is atomic by construction: `atomic` must be true or absent; `false` is \
                 not a supported mode"
                    .to_string(),
            ))
        }
        Some(_) => {
            return Err(BatchRequestError::request(
                "invalid_envelope",
                "batch payload \"atomic\" must be a boolean".to_string(),
            ))
        }
    }
    let dry_run = match payload.get("dryRun") {
        None => false,
        Some(Value::Bool(flag)) => *flag,
        Some(_) => {
            return Err(BatchRequestError::request(
                "invalid_envelope",
                "batch payload \"dryRun\" must be a boolean".to_string(),
            ))
        }
    };
    let operations = payload
        .get("operations")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            BatchRequestError::request(
                "invalid_envelope",
                "batch payload is missing the \"operations\" array".to_string(),
            )
        })?;
    if operations.len() > MAX_BATCH_OPERATIONS {
        return Err(BatchRequestError::request(
            "validation_error",
            format!(
                "a batch carries at most {MAX_BATCH_OPERATIONS} operations; this one carries {}",
                operations.len()
            ),
        ));
    }
    let mut decoded = Vec::with_capacity(operations.len());
    for (index, operation) in operations.iter().enumerate() {
        decoded.push(decode_batch_op(index, operation)?);
    }
    Ok(BatchRequest {
        operations: decoded,
        dry_run,
    })
}

/// Map a request-level envelope decode failure through the landed transport
/// table (it is a `{code,message}` refusal, never a §11 row).
fn decode_request_error(e: DecodeError) -> BatchRequestError {
    let status = crate::server::request_decode_status(&e).unwrap_or(400);
    let code = crate::wire::query::request_decode_code(&e).unwrap_or("invalid_json");
    BatchRequestError {
        failed_op: None,
        code,
        message: crate::wire::query::request_decode_message(&e),
        status,
    }
}

/// Decode **one** `{method, args}` op (§12 decision 4). The method must be on
/// [`BATCH_METHODS`]; the args are decoded by that route's own decoder through a
/// synthesized F2 envelope, so the op's structural checks are the single write's.
fn decode_batch_op(index: usize, operation: &Value) -> Result<BatchOp, BatchRequestError> {
    let object = operation.as_object().ok_or_else(|| {
        BatchRequestError::op(index, "the operation must be a JSON object".to_string())
    })?;
    let method = object
        .get("method")
        .and_then(Value::as_str)
        .ok_or_else(|| BatchRequestError::op(index, "missing string \"method\"".to_string()))?;
    if !BATCH_METHODS.contains(&method) {
        return Err(BatchRequestError::op(
            index,
            format!(
                "the method {method:?} is not on the batch allowlist {BATCH_METHODS:?} \
                 (ontology declarations/migrations are not v1 batch operations)"
            ),
        ));
    }
    let args = object
        .get("args")
        .ok_or_else(|| BatchRequestError::op(index, "missing \"args\"".to_string()))?;
    let envelope = Envelope::with_payload(json!({"method": method, "args": args}));
    match method {
        "createDocument" | "updateDocument" | "deleteDocument" => {
            decode_document_op(index, &envelope)
        }
        "createFact" => {
            let decoded = decode_create_fact_request(&envelope)
                .map_err(|e| BatchRequestError::op(index, decode_message(&e)))?;
            let citations = decoded.citation_pairs();
            Ok(BatchOp::CreateFact {
                wiki_id: decoded.wiki_id,
                document_id: decoded.document_id,
                node_id: decoded.node_id,
                fact_key: decoded.fact_key,
                value: decoded.value,
                citations,
                authorship: Authorship::from(decoded.authorship),
            })
        }
        "updateFact" => {
            let fact_key = args_fact_key(index, args)?;
            let decoded = decode_update_fact_request(&envelope)
                .map_err(|e| BatchRequestError::op(index, decode_message(&e)))?;
            let precondition = decoded
                .parsed_precondition()
                .map_err(|e| BatchRequestError::op_store(index, e))?;
            let citations = decoded.citation_pairs();
            Ok(BatchOp::UpdateFact {
                wiki_id: decoded.wiki_id,
                fact_key,
                request: UpdateFactRequest {
                    value: decoded.value,
                    citations,
                    node_id: decoded.node_id,
                },
                authorship: Authorship::from(decoded.authorship),
                precondition,
            })
        }
        "deleteFact" => {
            let fact_key = args_fact_key(index, args)?;
            let decoded = decode_delete_fact_request(&envelope)
                .map_err(|e| BatchRequestError::op(index, decode_message(&e)))?;
            let precondition = decoded
                .parsed_precondition()
                .map_err(|e| BatchRequestError::op_store(index, e))?;
            Ok(BatchOp::DeleteFact {
                wiki_id: decoded.wiki_id,
                fact_key,
                precondition,
            })
        }
        "approveFact" => {
            let decoded = decode_approve_fact_request(&envelope)
                .map_err(|e| BatchRequestError::op(index, decode_message(&e)))?;
            let replaces = decode_attestation_target(index, args)?;
            Ok(BatchOp::ApproveFact {
                wiki_id: decoded.wiki_id,
                fact_key: decoded.fact_key,
                reason: decoded.reason,
                caller: decoded.caller,
                authorship: Authorship::from(decoded.authorship),
                replaces,
            })
        }
        _ => decode_ontology_op(index, &envelope),
    }
}

/// **C4** — the approval's `replaces` argument (§12 decision 2): absent, `null`
/// or `"home"` is the fact's **home** (the default); `{"citation": {"documentId",
/// "nodeId"}}` is one named citation. Any other value is a 400 at that op's
/// index naming the accepted shapes — never a silent default.
fn decode_attestation_target(
    index: usize,
    args: &Value,
) -> Result<AttestationTarget, BatchRequestError> {
    let Some(raw) = args.get("replaces").filter(|v| !v.is_null()) else {
        return Ok(AttestationTarget::Home);
    };
    match raw {
        Value::String(text) if text == "home" => Ok(AttestationTarget::Home),
        Value::String(other) => Err(BatchRequestError::op(
            index,
            format!(
                "approveFact's \"replaces\" is \"home\" or \
                 {{\"citation\": {{\"documentId\", \"nodeId\"}}}}; {other:?} is neither"
            ),
        )),
        Value::Object(map) => {
            // **C4b (L10)** — the object is exactly `{"citation": …}`: a mixed
            // shape (`{"citation": …, "home": true}`) or any extra key is a 400,
            // never a silent default.
            if map.len() != 1 || !map.contains_key("citation") {
                return Err(BatchRequestError::op(
                    index,
                    "approveFact's \"replaces\" object must be exactly \
                     {\"citation\": {\"documentId\", \"nodeId\"}}"
                        .to_string(),
                ));
            }
            let citation = map
                .get("citation")
                .and_then(Value::as_object)
                .ok_or_else(|| {
                    BatchRequestError::op(
                        index,
                        "approveFact's \"replaces\" object must carry a \"citation\" object"
                            .to_string(),
                    )
                })?;
            // The citation object is exactly the two string keys.
            if citation.len() != 2
                || !citation.contains_key("documentId")
                || !citation.contains_key("nodeId")
            {
                return Err(BatchRequestError::op(
                    index,
                    "approveFact's \"replaces.citation\" is exactly string \
                     \"documentId\" and \"nodeId\""
                        .to_string(),
                ));
            }
            let document_id = citation.get("documentId").and_then(Value::as_str);
            let node_id = citation.get("nodeId").and_then(Value::as_str);
            match (document_id, node_id) {
                (Some(document_id), Some(node_id)) => Ok(AttestationTarget::Citation {
                    document_id: DocumentId(document_id.to_string()),
                    node_id: crate::NodeId(node_id.to_string()),
                }),
                _ => Err(BatchRequestError::op(
                    index,
                    "approveFact's \"replaces.citation\" requires string \"documentId\" and \
                     \"nodeId\""
                        .to_string(),
                )),
            }
        }
        other => Err(BatchRequestError::op(
            index,
            format!("approveFact's \"replaces\" is \"home\" or a citation object, not {other}"),
        )),
    }
}

/// The three document ops: the CRUD decoder, then the typed args variant. The
/// `body` is the landed `CreateDocumentRequest`/`UpdateDocumentRequest`; vectors
/// are empty, exactly as the served single-write CRUD route writes them.
fn decode_document_op(index: usize, envelope: &Envelope) -> Result<BatchOp, BatchRequestError> {
    let (method, args) = decode_crud_request(envelope)
        .map_err(|e| BatchRequestError::op(index, decode_message(&e)))?;
    match (method, args) {
        (CrudMethod::CreateDocument, CrudRequestArgs::CreateDocument { wiki_id, body, .. }) => {
            Ok(BatchOp::CreateDocument {
                wiki_id,
                title: body.title,
                tags: body.tags.unwrap_or_default(),
                author: body.author,
            })
        }
        (
            CrudMethod::UpdateDocument,
            CrudRequestArgs::UpdateDocument {
                document_id, body, ..
            },
        ) => Ok(BatchOp::UpdateDocument {
            document_id,
            graph: body.graph,
            vectors: Vec::new(),
            base_revision: body.base_revision,
            title: body.title,
            tags: body.tags,
        }),
        (CrudMethod::DeleteDocument, CrudRequestArgs::DeleteDocument { document_id, .. }) => {
            Ok(BatchOp::DeleteDocument { document_id })
        }
        (other, _) => Err(BatchRequestError::op(
            index,
            format!("method/args mismatch for {other:?}"),
        )),
    }
}

/// The annotation op: the ontology decoder must yield `assignOntologyInstance`,
/// then the identity is built exactly as `POST /ontology/instances` builds it
/// (a node by `documentId`+`nodeId`, a relationship by its six-term `edgeKey`).
fn decode_ontology_op(index: usize, envelope: &Envelope) -> Result<BatchOp, BatchRequestError> {
    let (_, args) = decode_ontology_request(envelope)
        .map_err(|e| BatchRequestError::op(index, decode_message(&e)))?;
    let OntologyRequestArgs::AssignOntologyInstance {
        entity,
        type_name,
        document_id,
        node_id,
        edge_key,
        properties,
    } = args
    else {
        return Err(BatchRequestError::op(
            index,
            "method/args mismatch for assignOntologyInstance".to_string(),
        ));
    };
    let entity = OntologyEntity::from_wire(&entity).ok_or_else(|| {
        BatchRequestError::op_store(
            index,
            StoreError::ValidationError(format!(
                "unknown ontology entity {entity:?}: expected \"node\" or \"relationship\""
            )),
        )
    })?;
    let identity = match entity {
        OntologyEntity::Node => match (document_id, node_id) {
            (Some(document_id), Some(node_id)) => OntologyIdentity::Node {
                document_id,
                node_id,
            },
            _ => {
                return Err(BatchRequestError::op_store(
                    index,
                    StoreError::ValidationError(
                        "a node instance requires documentId and nodeId".to_string(),
                    ),
                ))
            }
        },
        OntologyEntity::Relationship => match edge_key {
            Some(edge_key) => OntologyIdentity::Relationship(
                parse_edge_key_wire(&edge_key).map_err(|message| {
                    BatchRequestError::op_store(index, StoreError::ValidationError(message))
                })?,
            ),
            None => {
                return Err(BatchRequestError::op_store(
                    index,
                    StoreError::ValidationError(
                        "a relationship instance requires edgeKey".to_string(),
                    ),
                ))
            }
        },
    };
    Ok(BatchOp::AssignOntologyInstance {
        entity,
        type_name,
        identity,
        supplied: properties,
    })
}

/// The path-borne fact key of the single-write lifecycle routes: in a batch it
/// is `args.factKey`. Absent or non-string is a malformed op (400); an empty key
/// is left to the store's own `validation_error`.
fn args_fact_key(index: usize, args: &Value) -> Result<String, BatchRequestError> {
    args.get("factKey")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| {
            BatchRequestError::op(
                index,
                "the fact operation requires args.factKey (a batch has no path segment)"
                    .to_string(),
            )
        })
}

fn decode_message(e: &DecodeError) -> String {
    crate::wire::query::request_decode_message(e)
}

// ---------------------------------------------------------------------------
// Responses
// ---------------------------------------------------------------------------

/// The batch's `cursor`: the seq of the last `:Change` row it wrote (the last
/// non-zero token in op order), else the prior cursor (a batch of row-less
/// operations moves nothing — §12.1).
pub fn batch_cursor(outcomes: &[BatchOutcome], prior: u64) -> u64 {
    outcomes
        .iter()
        .rev()
        .find(|outcome| outcome.token != 0)
        .map(|outcome| outcome.token)
        .unwrap_or(prior)
}

/// The cited documents of a batch's fact results, unique and ordered — the
/// batched lookup's input (the M4/L9 projection rule).
pub fn cited_documents(outcomes: &[BatchOutcome]) -> Vec<DocumentId> {
    let mut unique: BTreeSet<DocumentId> = BTreeSet::new();
    for outcome in outcomes {
        match &outcome.result {
            BatchResult::Fact(fact) | BatchResult::FactDeleted(fact) => {
                unique.extend(crate::facts::citation_documents_of(&fact.citations));
            }
            // C4 — the approved fact's citations plus the attestation document
            // itself (the projection's block reads its `at`/`created_at`).
            BatchResult::FactApproved { fact, attestation } => {
                unique.extend(crate::facts::citation_documents_of(&fact.citations));
                unique.insert(attestation.document_id.clone());
            }
            BatchResult::Document(_)
            | BatchResult::DocumentDeleted(_)
            | BatchResult::OntologyInstance(_) => {}
        }
    }
    unique.into_iter().collect()
}

/// The success payload (§4/§12.1): `{results, commitTokens, cursor, valid}`.
pub fn encode_batch_success(
    operations: &[BatchOp],
    outcomes: &[BatchOutcome],
    cited_wikis: &HashMap<DocumentId, WikiId>,
    cursor: u64,
) -> Envelope {
    let results: Vec<Value> = outcomes
        .iter()
        .enumerate()
        .map(|(index, outcome)| result_value(operations.get(index), cited_wikis, outcome))
        .collect();
    let tokens: Vec<String> = outcomes
        .iter()
        .map(|outcome| outcome.token.to_string())
        .collect();
    Envelope::with_payload(json!({
        "results": results,
        "commitTokens": tokens,
        "cursor": cursor.to_string(),
        "valid": true,
    }))
}

/// The `dryRun` success payload (§4/§12 decision 5): `{valid, results}` — no
/// `commitTokens` and no `cursor`, because nothing was committed. A created
/// document's id is the preview id the commit *would* have used.
pub fn encode_batch_dry_run(
    operations: &[BatchOp],
    outcomes: &[BatchOutcome],
    cited_wikis: &HashMap<DocumentId, WikiId>,
) -> Envelope {
    let results: Vec<Value> = outcomes
        .iter()
        .enumerate()
        .map(|(index, outcome)| result_value(operations.get(index), cited_wikis, outcome))
        .collect();
    Envelope::with_payload(json!({
        "valid": true,
        "results": results,
    }))
}

/// The failure body (§4): the op-level shape `{failedOp, error:{code,message},
/// applied}`; a request-level refusal (`failed_op == None`) is the standard
/// transport `{code,message}` body. `applied` is `false` for every ordinary
/// refusal; it is `true` only when the graph transaction landed and a
/// post-commit side effect (the lexical sidecar) then failed.
pub fn encode_batch_failure(
    failed_op: Option<usize>,
    code: &str,
    message: &str,
    applied: bool,
) -> Value {
    match failed_op {
        Some(index) => json!({
            "failedOp": index,
            "error": {"code": code, "message": message},
            "applied": applied,
        }),
        None => json!({"code": code, "message": message}),
    }
}

/// One op's result body: the **same** body its single-write route returns.
/// The fact projections need the fact's wiki (the op names it) and the cited
/// documents' wikis (one batched read, missing cells degrade to `null`).
fn result_value(
    operation: Option<&BatchOp>,
    cited_wikis: &HashMap<DocumentId, WikiId>,
    outcome: &BatchOutcome,
) -> Value {
    match &outcome.result {
        BatchResult::Document(document) => serde_json::to_value(document).unwrap_or(Value::Null),
        BatchResult::DocumentDeleted(_) => Value::Null,
        BatchResult::Fact(fact) => {
            let wiki = fact_wiki(operation);
            serde_json::to_value(crate::facts::project_fact(&wiki, cited_wikis, fact))
                .unwrap_or(Value::Null)
        }
        BatchResult::FactDeleted(fact) => {
            let wiki = fact_wiki(operation);
            serde_json::to_value(crate::facts::project_fact(&wiki, cited_wikis, fact))
                .unwrap_or(Value::Null)
        }
        // **C4** — the approved fact's E1 view **plus** the additive
        // `attestation` block (§12 decision 2: the read exposes the coordinate;
        // its presence is the operator assertion, never a silently healthy
        // substitution). The attestation's document id is the block's
        // `document_id` — for the home form, the fact's own `document_id` too.
        BatchResult::FactApproved { fact, attestation } => {
            let wiki = fact_wiki(operation);
            serde_json::to_value(crate::facts::project_fact_attested(
                &wiki,
                cited_wikis,
                fact,
                Some(attestation),
            ))
            .unwrap_or(Value::Null)
        }
        BatchResult::OntologyInstance(instance) => instance.to_wire(),
    }
}

/// The fact's wiki as the op named it (the executor pairs op and outcome by
/// index; a missing pairing falls back to the empty scope, which only affects
/// the read-only `cross_wiki` marks of the preview).
fn fact_wiki(operation: Option<&BatchOp>) -> WikiId {
    match operation {
        Some(
            BatchOp::CreateFact { wiki_id, .. }
            | BatchOp::UpdateFact { wiki_id, .. }
            | BatchOp::DeleteFact { wiki_id, .. }
            | BatchOp::ApproveFact { wiki_id, .. },
        ) => wiki_id.clone(),
        _ => WikiId(String::new()),
    }
}
