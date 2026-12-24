//! `WIKI-EXPORT` — the **per-wiki graph export** (`GET /wikis/:id/export`,
//! `route_bijection()` row **45**).
//!
//! Contract: `docs/specs/wiki-export-review.md` (**REVISION 4**) — clauses
//! **WX-1…WX-13** (§3), invariants **INV-EX-1…INV-EX-9** (§6), the decisions
//! **D-EX-1…D-EX-7** as ruled (§8.1) and §5.1's **Ordering** record (this route
//! is row 45, after the settings rows 42–44). The consumer-facing half is
//! `docs/specs/engine-wire-contract.md` §14.14.
//!
//! This module owns the **wire shapes** and the **query parse** only:
//!
//! * the head — `format`, `format_version`, `wiki_id`, `wiki`, `watermark`,
//!   `limit`, `cursor`, `complete`, `retry`, `counts`, `ontology` (WX-4/WX-5);
//! * the item stream — `{kind:"document", document:<the `result` member of
//!   `GET /documents/:id`>}` and `{kind:"fact", fact:<the E1 `FactView`,
//!   verbatim>}`, one discriminator-tagged stream sharing **one** cursor space
//!   (WX-5/WX-8);
//! * the cursor — `"<watermark>:<ordinal>"`, the second term the **item ordinal
//!   already delivered** (WX-4/WX-7), and its two refusals split by cause
//!   (**WX-13**): a **malformed** cursor is `400 validation_error`; a cursor
//!   whose **watermark differs** restarts at ordinal 0.
//!
//! The two spellings are deliberate (§4.2): the export's **own** head and item
//! envelope are **snake_case**, like the plain-JSON paged-read family's own
//! fields; the **embedded** bodies keep their landed spelling (a document is the
//! `Document` serde body, a fact is `FactView`'s). The **one** divergence is the
//! ontology summary — `GET /ontology`'s body is camelCase, and the export
//! carries its own four-field snake_case summary instead of embedding that body
//! (WX-5(v), D-EX-5): no registry body, no `valid`, no `errors`, no version log,
//! no declared name (INV-EX-9).
//!
//! **Read-only.** Nothing here writes: no `:Change` row, no cursor advance, no
//! revision bump, no ontology revalidation (WX-2/INV-EX-1). The page's content
//! is read in `src/relate/store.rs::export_wiki_page`, which is where WX-3's
//! **token → content → token** sandwich over the committed change head lives.

use std::collections::HashMap;

use serde::Serialize;

use crate::facts::FactView;
use crate::{StoreError, Wiki};

/// WX-4/§4.4 — the format label and its version (D-EX-1: the `result` member of
/// `GET /documents/:id` labelled `provident-graph/1` v1).
pub const EXPORT_FORMAT: &str = "provident-graph/1";
pub const EXPORT_FORMAT_VERSION: u64 = 1;

/// WX-7 — the page's window: `limit` **1..=100, default 50**.
///
/// **E1b/L-6 — the bound has one source.** These are the record family's own
/// window (`should::SHOULD_LIST_LIMIT_{DEFAULT,MAX}`, the settings/rules/waivers
/// lists' bound), re-exported under the export's names rather than re-spelled:
/// a second literal `50`/`100` is exactly how a later change to the family's
/// window would leave one route serving a bound the contract no longer states.
pub const EXPORT_LIMIT_DEFAULT: u64 = crate::relate::should::SHOULD_LIST_LIMIT_DEFAULT;
pub const EXPORT_LIMIT_MAX: u64 = crate::relate::should::SHOULD_LIST_LIMIT_MAX;

/// WX-3 — the number of sandwich attempts before the `retry: true` outcome. A
/// commit landing inside the window is normal traffic; a store that never lets
/// the window close is answered honestly rather than with a `503` (F-13).
pub const EXPORT_SNAPSHOT_ATTEMPTS: u32 = 3;

/// WX-4/WX-7 — a parsed resume cursor: the watermark it belongs to and the
/// **item ordinal already delivered** (not a page number).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExportCursor {
    pub watermark: u64,
    pub ordinal: u64,
}

/// A parsed `GET /wikis/:id/export` query. Both values have already passed the
/// wire's shape gates, so the store needs no second parse (WX-7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportQuery {
    pub limit: u64,
    pub cursor: Option<ExportCursor>,
}

/// What a stored item is — the **open** discriminator (WX-5/WX-11(e),
/// T-EX-18). The producer emits only these two today; the consumer contract is
/// that an item whose `kind` it does not recognise is **skipped**, never an
/// error, which is what makes a later additive kind non-breaking.
// The two payloads differ in size (`FactView` carries its fields inline, a
// `Value` is a boxed tree). An item is built once per page and serialised
// immediately, never collected in bulk, so boxing the fact would buy an
// allocation per item and nothing else — the `CrudRequestArgs` precedent.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ExportItem {
    /// WX-5(ii)/F-9 — the `result` member of `GET /documents/:id`, verbatim.
    Document { document: serde_json::Value },
    /// WX-5(iii)/F-16 — the E1 `FactView`, verbatim (it has no `last_seq`).
    Fact { fact: FactView },
}

/// WX-5(iv) — the **wiki's** size (not the page's): exactly two members, so
/// there is no `instances` (D-EX-6 keeps instances out of v1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct ExportCounts {
    pub documents: u64,
    pub facts: u64,
}

/// WX-5(v)/D-EX-5 — the ontology summary's four **custom** counts, in this
/// head's own **snake_case** spelling (the seven built-ins are never counted,
/// `src/ontology.rs::OntologyCounts::custom`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct ExportOntologyCounts {
    pub node_types: u64,
    pub relationship_types: u64,
    pub properties: u64,
    pub constraints: u64,
}

/// WX-5(v)/INV-EX-9 — the **store-scoped** registry summary: `version`,
/// `registry_schema_version` and the four custom counts, and nothing else. It is
/// **outside** the watermark's claim: a declaration may move it while
/// `watermark` stands still, and it is never a claim about this wiki's rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ExportOntology {
    pub version: u64,
    pub registry_schema_version: u32,
    pub counts: ExportOntologyCounts,
}

/// One page of the export (§4.2's head + the item stream). Field order is the
/// serialisation order (`serde_json` runs with `preserve_order`), and nothing
/// here is time-varying (WX-8/INV-EX-3): two exports of an unchanged wiki and
/// an unchanged registry are byte-identical.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportPage {
    pub format: &'static str,
    pub format_version: u64,
    pub wiki_id: String,
    pub wiki: Wiki,
    /// WX-3's committed change head, a **decimal string** (WX-4).
    pub watermark: String,
    pub limit: u64,
    /// The **resume** cursor for the next page, `"<watermark>:<ordinal>"` in
    /// **canonical decimal** terms (an echoed request cursor is normalised:
    /// `cursor=007:012` comes back as `"7:12"`); `null` when this page is
    /// complete (WX-7).
    ///
    /// **`null` is not by itself a completion claim.** A **first-page retry**
    /// carries `cursor: null` with `complete: false`: the request had no cursor
    /// to echo, so there is nothing to hand back. On a retry page the only
    /// members that mean anything are `watermark`, `retry` and `complete` —
    /// `wiki`, `counts` and `ontology` are advisory reads of the attempt, never
    /// a claim about a served page (and `items` is always empty there).
    pub cursor: Option<String>,
    pub complete: bool,
    /// `true` **only** for the "the store moved under this page" outcome
    /// (WX-3/WX-7): `items: []`, `complete: false`, and the request's own
    /// cursor (normalised) echoed; a first-page retry echoes `null`.
    pub retry: bool,
    pub counts: ExportCounts,
    pub ontology: ExportOntology,
    pub items: Vec<ExportItem>,
}

/// WX-7 — parse the query map. An unparseable, a zero and an over-100 `limit`
/// are **one** `400 validation_error` naming the parameter and the bound; a
/// **malformed** cursor is the same code (WX-13's divergence — the sibling
/// pagers silently restart on garbage, this route refuses it). An unknown
/// parameter is ignored, the paged-read family's rule.
pub fn parse_export_query(params: &HashMap<String, String>) -> Result<ExportQuery, StoreError> {
    let limit = match params.get("limit") {
        None => EXPORT_LIMIT_DEFAULT,
        Some(raw) => raw
            .parse::<u64>()
            .ok()
            .filter(|value| (1..=EXPORT_LIMIT_MAX).contains(value))
            .ok_or_else(|| {
                StoreError::ValidationError(format!("limit must be in 1..={EXPORT_LIMIT_MAX}"))
            })?,
    };
    let cursor = match params.get("cursor") {
        None => None,
        Some(raw) => Some(parse_export_cursor(raw)?),
    };
    Ok(ExportQuery { limit, cursor })
}

/// WX-4/WX-7/WX-13 — parse `"<watermark>:<ordinal>"`: exactly two non-empty
/// **decimal** terms. Anything else (`"abc"`, `"1:"`, `":2"`, `"1:2:3"`,
/// `"-1:0"`) is the malformed-cursor refusal.
pub fn parse_export_cursor(raw: &str) -> Result<ExportCursor, StoreError> {
    let malformed = || {
        StoreError::ValidationError(
            "cursor must be \"<watermark>:<ordinal>\" (two decimal terms)".to_string(),
        )
    };
    let (watermark, ordinal) = raw.split_once(':').ok_or_else(malformed)?;
    if ordinal.contains(':') {
        return Err(malformed());
    }
    let decimal = |term: &str| -> Option<u64> {
        if term.is_empty() || !term.bytes().all(|byte| byte.is_ascii_digit()) {
            None
        } else {
            term.parse::<u64>().ok()
        }
    };
    Ok(ExportCursor {
        watermark: decimal(watermark).ok_or_else(malformed)?,
        ordinal: decimal(ordinal).ok_or_else(malformed)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cursor_is_two_decimal_terms_and_nothing_else() {
        assert_eq!(
            parse_export_cursor("1234:12"),
            Ok(ExportCursor {
                watermark: 1234,
                ordinal: 12
            })
        );
        for malformed in ["abc", "1:", ":2", "1:2:3", "-1:0", "", "1", "1: 2"] {
            match parse_export_cursor(malformed) {
                Err(StoreError::ValidationError(message)) => {
                    assert!(message.contains("cursor"), "{malformed:?} → {message}")
                }
                other => panic!("{malformed:?} must be refused, got {other:?}"),
            }
        }
    }

    #[test]
    fn the_window_is_one_to_a_hundred_and_defaults_to_fifty() {
        let empty = HashMap::new();
        assert_eq!(parse_export_query(&empty).unwrap().limit, 50);
        for accepted in ["1", "100"] {
            let params = HashMap::from([("limit".to_string(), accepted.to_string())]);
            assert_eq!(
                parse_export_query(&params).unwrap().limit,
                accepted.parse::<u64>().unwrap()
            );
        }
        for refused in ["0", "101", "-1", "abc", "1.5", ""] {
            let params = HashMap::from([("limit".to_string(), refused.to_string())]);
            match parse_export_query(&params) {
                Err(StoreError::ValidationError(message)) => {
                    assert!(message.contains("limit") && message.contains("100"))
                }
                other => panic!("limit={refused:?} must be refused, got {other:?}"),
            }
        }
    }
}
