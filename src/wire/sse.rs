//! §7.2 F2 — single-event SSE framing `event: <type>\ndata: <json>\n\n`.
//! Contract: `docs/specs/engine-wire-contract.md` §4.4 / §8, and the **second
//! event family** (`cursor`/`change`) of §4.7 —
//! `docs/specs/u4-cursor-paged-reads.md` §2.3/§3.6, whose pinned home for the
//! change-family codec is this module (G3).

use serde_json::Value;

use crate::store::RagChunk;
use crate::wire::codecs;
use crate::wire::decode::{decode_chunk_payload, DecodeError};

/// The single-event SSE `event:` type derived from a `RagChunk`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SseEventType {
    Result,
    Done,
    Error,
}

fn event_label(t: SseEventType) -> &'static str {
    match t {
        SseEventType::Result => "result",
        SseEventType::Done => "done",
        SseEventType::Error => "error",
    }
}

/// The `SseEventType` for a chunk (`Result`/`Done`/`Error`).
pub fn event_type(chunk: &RagChunk) -> SseEventType {
    match chunk {
        RagChunk::Result(_) => SseEventType::Result,
        RagChunk::Done => SseEventType::Done,
        RagChunk::Error(_) => SseEventType::Error,
    }
}

/// Emit exactly one event: `event: <type>\ndata: <json>\n\n` (§4.4 framing).
/// The `data:` line is the single-line canonical chunk JSON.
pub fn encode_event(chunk: &RagChunk) -> String {
    let t = event_label(event_type(chunk));
    let data = codecs::chunk_payload(chunk).to_string();
    format!("event: {t}\ndata: {data}\n\n")
}

/// Decode a single SSE frame back to the chunk (round-trip; malformed frames /
/// event–data mismatch / bad JSON / result-body validation are `DecodeError`s).
pub fn decode_event(frame: &str) -> Result<RagChunk, DecodeError> {
    // Expected exact: <event: t>\n<data: json>\n\n  → split yields 4 parts.
    let parts: Vec<&str> = frame.split('\n').collect();
    if parts.len() != 4
        || !parts[0].starts_with("event: ")
        || !parts[1].starts_with("data: ")
        || !parts[2].is_empty()
        || !parts[3].is_empty()
    {
        return Err(DecodeError::InvalidEnvelope(
            "SSE frame must be exactly 'event: <t>\\ndata: <json>\\n\\n'".to_string(),
        ));
    }
    let event = &parts[0]["event: ".len()..];
    let data = &parts[1]["data: ".len()..];

    let val: Value =
        serde_json::from_str(data).map_err(|e| DecodeError::InvalidJson(e.to_string()))?;
    let data_type = val
        .get("type")
        .and_then(|x| x.as_str())
        .ok_or_else(|| DecodeError::InvalidJson("data JSON has no string \"type\"".to_string()))?;
    if data_type != event {
        return Err(DecodeError::EventTypeMismatch {
            event: event.to_string(),
            data_type: data_type.to_string(),
        });
    }
    decode_chunk_payload(&val)
}

// ---------------------------------------------------------------------------
// §7.2 U4 §2.3/§3.6 — the change family (`cursor`/`change`) of the SAME frame
// codec (`docs/specs/u4-cursor-paged-reads.md` §3.6; F2 §4.7).
// ---------------------------------------------------------------------------

/// U4 §2.3 — the change-family frame, a **closed two-variant** family. The wire
/// keys are the binding names (`type`/`cursor`/`wikiId`/`kind`/`nodeIds`/
/// `edgeIds`/`timestamp`, camelCase); the Rust field names below are the
/// Implementer's (§2.3's naming discipline).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeEvent {
    /// Frame 1 of every connection: `{"type":"cursor","cursor":"<opaque>"}`.
    Cursor {
        /// The current cursor (the decimal rendering of the committed `seq`).
        cursor: String,
    },
    /// One frame per committed journal entry: the **exact** key set
    /// `{type, cursor, wikiId, kind, nodeIds, edgeIds, timestamp}`.
    Change {
        /// The committed entry's cursor.
        cursor: String,
        /// The affected wiki, or `None` (rendered `null`) when the entry is not
        /// wiki-scoped — permitted and never fabricated (§3.8).
        wiki_id: Option<String>,
        /// The committed entry's `op` token (the closed 20-token set, §3.6).
        kind: String,
        /// The affected node ids (opaque strings).
        node_ids: Vec<String>,
        /// The affected edges, each the §3.7 six-term canonical JSON array.
        edge_ids: Vec<String>,
        /// The committed entry's ISO-8601 UTC timestamp.
        timestamp: String,
    },
}

/// U4 §2.3/§3.6 — decode one change-family frame. The framing rules of §4.4 are
/// reused verbatim (one `event:` line, one single-line `data:` line, a terminal
/// blank line), the label **must** equal the data JSON's `"type"`, and the field
/// set is **exact** — no additive key, no missing key, no wrongly-typed key.
///
/// Errors: a malformed frame or an absent/non-string `type` ⇒ `InvalidJson`; a
/// `result`/`done`/`error` type (the `RagChunk` family) ⇒ `UnknownType`; a
/// label/type mismatch ⇒ `EventTypeMismatch`; a frame that violates the exact
/// field set ⇒ `InvalidJson`. Never panics; never `Ok` for a violating frame.
pub fn decode_change_event(frame: &str) -> Result<ChangeEvent, DecodeError> {
    let parts: Vec<&str> = frame.split('\n').collect();
    if parts.len() != 4
        || !parts[0].starts_with("event: ")
        || !parts[1].starts_with("data: ")
        || !parts[2].is_empty()
        || !parts[3].is_empty()
    {
        return Err(DecodeError::InvalidEnvelope(
            "SSE frame must be exactly 'event: <t>\\ndata: <json>\\n\\n'".to_string(),
        ));
    }
    let event = &parts[0]["event: ".len()..];
    let data = &parts[1]["data: ".len()..];
    let val: Value =
        serde_json::from_str(data).map_err(|e| DecodeError::InvalidJson(e.to_string()))?;
    let data_type = val
        .get("type")
        .and_then(|x| x.as_str())
        .ok_or_else(|| DecodeError::InvalidJson("data JSON has no string \"type\"".to_string()))?;
    if data_type != event {
        return Err(DecodeError::EventTypeMismatch {
            event: event.to_string(),
            data_type: data_type.to_string(),
        });
    }
    match data_type {
        "cursor" => {
            if val.as_object().map(|o| o.len()) != Some(2) {
                return Err(DecodeError::InvalidJson(
                    "a cursor frame is exactly {\"type\",\"cursor\"}".to_string(),
                ));
            }
            let cursor = string_field(&val, "cursor")?;
            Ok(ChangeEvent::Cursor { cursor })
        }
        "change" => {
            const KEYS: [&str; 7] = [
                "type",
                "cursor",
                "wikiId",
                "kind",
                "nodeIds",
                "edgeIds",
                "timestamp",
            ];
            let obj = val
                .as_object()
                .ok_or_else(|| DecodeError::InvalidJson("a frame is a JSON object".to_string()))?;
            if obj.len() != KEYS.len() || !KEYS.iter().all(|k| obj.contains_key(*k)) {
                return Err(DecodeError::InvalidJson(
                    "a change frame's field set is EXACT: {type, cursor, wikiId, kind, nodeIds, \
                     edgeIds, timestamp}"
                        .to_string(),
                ));
            }
            let cursor = string_field(&val, "cursor")?;
            let kind = string_field(&val, "kind")?;
            let timestamp = string_field(&val, "timestamp")?;
            let wiki_id = match val.get("wikiId") {
                Some(Value::Null) | None => None,
                Some(Value::String(s)) => Some(s.clone()),
                Some(_) => {
                    return Err(DecodeError::InvalidJson(
                        "wikiId is a string or null".to_string(),
                    ))
                }
            };
            let node_ids = string_array(&val, "nodeIds")?;
            let edge_ids = string_array(&val, "edgeIds")?;
            Ok(ChangeEvent::Change {
                cursor,
                wiki_id,
                kind,
                node_ids,
                edge_ids,
                timestamp,
            })
        }
        other => Err(DecodeError::UnknownType(other.to_string())),
    }
}

/// A required non-null string field of a change-family frame.
fn string_field(val: &Value, key: &str) -> Result<String, DecodeError> {
    val.get(key)
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .ok_or_else(|| DecodeError::InvalidJson(format!("{key} is a non-null string")))
}

/// A required array-of-strings field of a change-family frame.
fn string_array(val: &Value, key: &str) -> Result<Vec<String>, DecodeError> {
    let items = val
        .get(key)
        .and_then(|v| v.as_array())
        .ok_or_else(|| DecodeError::InvalidJson(format!("{key} is an array of strings")))?;
    items
        .iter()
        .map(|item| {
            item.as_str()
                .map(str::to_string)
                .ok_or_else(|| DecodeError::InvalidJson(format!("{key} is an array of strings")))
        })
        .collect()
}
