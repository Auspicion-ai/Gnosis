//! `WIKI-EXPORT` — the **per-wiki graph export** (`GET /wikis/:id/export`,
//! `route_bijection()` row **45**).
//!
//! Contract: `docs/specs/wiki-export-review.md` (**REVISION 6** — the
//! `ONTOLOGY-WIKI-SCOPED` stage-2 amendment; revision 5 is the E1b fix pass) —
//! clauses **WX-1…WX-13** (§3), invariants **INV-EX-1…INV-EX-9** (§6, `INV-EX-9`
//! restated), the decisions **D-EX-1…D-EX-7** (§8.1; `D-EX-5`/`D-EX-6` reopened
//! and resolved by OW-14/OW-15) and §5.1's **Ordering** record (this route is
//! row 45, after the settings rows 42–44). The export's ontology/instance half
//! is **`ontology-wiki-scoped-review.md` OW-14/OW-15** (C-5, E6). The
//! consumer-facing half is `docs/specs/engine-wire-contract.md` §14.14.
//!
//! This module owns the **wire shapes** and the **query parse** only:
//!
//! * the head — `format`, `format_version`, `wiki_id`, `wiki`, `watermark`,
//!   `ontology_version`, `limit`, `cursor`, `complete`, `retry`, `counts`,
//!   `ontology` (WX-4/WX-5, OW-14);
//! * the item stream — `{kind:"document", document:<the `result` member of
//!   `GET /documents/:id`>}`, `{kind:"fact", fact:<the E1 `FactView`,
//!   verbatim>}` and `{kind:"instance", entity, type, identity, properties,
//!   wikiId}` (OW-14/OW-15), one discriminator-tagged stream sharing **one**
//!   cursor space (WX-5/WX-8);
//! * the cursor — `"<watermark>:<ordinal>"`, the second term the **item ordinal
//!   already delivered** (WX-4/WX-7), and its two refusals split by cause
//!   (**WX-13**): a **malformed** cursor is `400 validation_error`; a cursor
//!   whose **watermark differs** restarts at ordinal 0.
//!
//! The two spellings are deliberate (§4.2): the export's **own** head and item
//! envelope are **snake_case**, like the plain-JSON paged-read family's own
//! fields; the **embedded** bodies keep their landed spelling (a document is the
//! `Document` serde body, a fact is `FactView`'s, an instance is the instance
//! read's camelCase item). The `ontology` block is the export's **own**
//! snake_case projection of **this wiki's** registry — never `GET /ontology`'s
//! camelCase store body (WX-5(v), OW-14). Its declarations keep the block's own
//! spelling all the way down (a property's `value_type`, not `valueType`; the
//! instance item stays the read's camelCase island, `wikiId`).
//!
//! **Read-only.** Nothing here writes: no `:Change` row, no cursor advance, no
//! revision bump, no ontology revalidation (WX-2/INV-EX-1). The page's content
//! is read in `src/relate/store.rs::export_wiki_page`, which is where WX-3's
//! **token → content → token** sandwich over the committed change head lives —
//! and, since `OW-S2b`/AR2-01, the second token's **`o1` → instance content →
//! `o2`** sandwich (a moved ontology window retries, never tears the page).

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

use crate::facts::FactView;
use crate::ontology::{
    OntologyConstraintDeclaration, OntologyConstraintKind, OntologyEntity,
    OntologyPropertyDeclaration, OntologyTypeDeclaration, OntologyValueType, OntologyVersionEntry,
    MAX_VERSION_ENTRIES,
};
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
/// T-EX-18). The producer emits three today (OW-14's `instance` kind is the
/// third); the consumer contract is that an item whose `kind` it does not
/// recognise is **skipped**, never an error, which is what makes a later
/// additive kind non-breaking.
// The payloads differ in size (`FactView` carries its fields inline, a `Value`
// is a boxed tree). An item is built once per page and serialised immediately,
// never collected in bulk, so boxing the fact would buy an allocation per item
// and nothing else — the `CrudRequestArgs` precedent.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ExportItem {
    /// WX-5(ii)/F-9 — the `result` member of `GET /documents/:id`, verbatim.
    Document { document: serde_json::Value },
    /// WX-5(iii)/F-16 — the E1 `FactView`, verbatim (it has no `last_seq`).
    Fact { fact: FactView },
    /// **OW-14/OW-15 — an annotation instance.** The landed instance read's item
    /// shape (`{identity, type, properties}`) plus the row's `entity` and its
    /// `wikiId` (OW-14's literal item shape, which keeps the read's camelCase
    /// island). `forked` is deliberately absent: the fork relabels annotation
    /// rows, it does not flag them (only declarations carry provenance).
    Instance {
        entity: OntologyEntity,
        #[serde(rename = "type")]
        type_name: String,
        identity: serde_json::Value,
        properties: BTreeMap<String, serde_json::Value>,
        #[serde(rename = "wikiId")]
        wiki_id: String,
    },
}

/// WX-5(iv)/OW-14 — the **wiki's** size (not the page's): documents, facts and
/// the annotation instances the per-wiki accessor can now count. Exactly three
/// members, one per item family.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct ExportCounts {
    pub documents: u64,
    pub facts: u64,
    pub instances: u64,
}

/// WX-5(v)/OW-14 — the ontology block's four **custom** counts, in this head's
/// own **snake_case** spelling (the seven built-ins are never counted,
/// `src/ontology.rs::OntologyCounts::custom`). The head's `instances` is not one
/// of them: it counts item rows, not declarations.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct ExportOntologyCounts {
    pub node_types: u64,
    pub relationship_types: u64,
    pub properties: u64,
    pub constraints: u64,
}

/// OW-14 — one type declaration in the block, projected into the block's own
/// **snake_case** spelling (the `GET /ontology` body is camelCase and this is
/// not it). Every field the import needs to replay the declaration travels,
/// including the `forked` provenance flag (C-1/H-3).
///
/// **`ONTOLOGY-WIKI-SCOPED` stage 3 (2026-12-24).** The struct is `Deserialize`
/// as well as `Serialize`: the import decodes the artifact's block into **these**
/// types, so the two sides of the round trip cannot drift into two spellings of
/// one member (`content_hash`, `wiki_id`, `forked`, `forked_at`). `serde(default)`
/// on the members the producer *omits* when they are empty/false
/// (`forked`/`forked_at`) is what makes an emitted block re-readable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportTypeDeclaration {
    pub entity: OntologyEntity,
    pub name: String,
    pub content_hash: String,
    pub version: u64,
    pub at: String,
    #[serde(default)]
    pub deprecated: bool,
    pub wiki_id: String,
    #[serde(default)]
    pub forked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forked_at: Option<String>,
}

/// OW-14/OW-15 — one property declaration in the block. The **definition**
/// (`value_type`, `required`, `default`) is what distinguishes `Person.email`
/// in one wiki from `Person.email` in another, so it travels. `Deserialize` for
/// the import's decode of the same block (stage 3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportPropertyDeclaration {
    pub entity: OntologyEntity,
    #[serde(rename = "type")]
    pub type_name: String,
    pub name: String,
    pub value_type: OntologyValueType,
    pub required: bool,
    #[serde(default)]
    pub default: Option<serde_json::Value>,
    pub content_hash: String,
    pub version: u64,
    pub at: String,
    pub wiki_id: String,
    #[serde(default)]
    pub forked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forked_at: Option<String>,
}

/// OW-14/OW-15 — one constraint declaration in the block. `Deserialize` for the
/// import's decode of the same block (stage 3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportConstraintDeclaration {
    pub entity: OntologyEntity,
    #[serde(rename = "type")]
    pub type_name: String,
    pub property: String,
    pub kind: OntologyConstraintKind,
    pub name: String,
    pub content_hash: String,
    pub version: u64,
    pub at: String,
    pub wiki_id: String,
    #[serde(default)]
    pub forked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forked_at: Option<String>,
}

/// OW-14/OW-15 — one entry of the wiki's append-only `versions` log. **The log
/// travels** (reading 1): OW-15 restores *the artifact's* log (bounded at
/// [`MAX_VERSION_ENTRIES`]), so a block without it would restore a wiki whose
/// history is empty and could not answer "what changed when". A restore loses
/// nothing it is allowed to claim when the log is carried; omitting it would
/// lose the op/at/content-hash history and make a post-import re-export differ
/// from the artifact in a field the contract says is restored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportVersionEntry {
    pub version: u64,
    pub op: String,
    pub entity: OntologyEntity,
    pub name: String,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub type_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub property: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    pub at: String,
    pub content_hash: String,
    #[serde(default)]
    pub wiki_id: String,
}

/// OW-14 — **this wiki's** registry as the export's `ontology` block: version,
/// record format, the wiki's identity and term, the derived `definitions`
/// marker, the wiki's `valid`/`errors` snapshot, its declarations, the four
/// custom counts and its `versions` log. It is **not** the store's summary
/// (INV-OW-9): two wikis with different vocabularies serve different blocks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportOntology {
    pub version: u64,
    pub registry_schema_version: u32,
    pub wiki_id: String,
    pub wiki_term: String,
    /// Derived from the declarations, never trusted from a caller: `"own"` iff
    /// no declaration carries `forked:true`, else `"inherited"` (C-1).
    pub definitions: &'static str,
    pub valid: bool,
    pub errors: Vec<String>,
    pub node_types: Vec<ExportTypeDeclaration>,
    pub relationship_types: Vec<ExportTypeDeclaration>,
    pub properties: Vec<ExportPropertyDeclaration>,
    pub constraints: Vec<ExportConstraintDeclaration>,
    pub counts: ExportOntologyCounts,
    pub versions: Vec<ExportVersionEntry>,
}

impl ExportOntology {
    /// Project **one wiki's** already-filtered declarations into the block.
    ///
    /// The caller (`RelateStore::export_ontology_for`) filters the registry to
    /// the wiki; this fn owns the block's spelling, its derived `definitions`
    /// marker and the version-log bound, so there is one place the block's shape
    /// is decided.
    #[allow(clippy::too_many_arguments)]
    pub fn from_wiki(
        wiki_id: &str,
        wiki_term: &str,
        version: u64,
        registry_schema_version: u32,
        valid: bool,
        errors: Vec<String>,
        types: &[OntologyTypeDeclaration],
        properties: &[OntologyPropertyDeclaration],
        constraints: &[OntologyConstraintDeclaration],
        versions: &[OntologyVersionEntry],
    ) -> Self {
        let forked = types.iter().any(|d| d.forked)
            || properties.iter().any(|d| d.forked)
            || constraints.iter().any(|d| d.forked);
        let counts = crate::ontology::OntologyCounts::custom(types, properties, constraints);
        let type_projection = |declaration: &OntologyTypeDeclaration| ExportTypeDeclaration {
            entity: declaration.entity,
            name: declaration.name.clone(),
            content_hash: declaration.content_hash.clone(),
            version: declaration.version,
            at: declaration.at.clone(),
            deprecated: declaration.deprecated,
            wiki_id: declaration.wiki_id.clone(),
            forked: declaration.forked,
            forked_at: declaration.forked_at.clone(),
        };
        let node_types: Vec<ExportTypeDeclaration> = types
            .iter()
            .filter(|d| d.entity == OntologyEntity::Node)
            .map(type_projection)
            .collect();
        let relationship_types: Vec<ExportTypeDeclaration> = types
            .iter()
            .filter(|d| d.entity == OntologyEntity::Relationship)
            .map(type_projection)
            .collect();
        let properties: Vec<ExportPropertyDeclaration> = properties
            .iter()
            .map(|declaration| ExportPropertyDeclaration {
                entity: declaration.entity,
                type_name: declaration.type_name.clone(),
                name: declaration.name.clone(),
                value_type: declaration.value_type,
                required: declaration.required,
                default: declaration.default.clone(),
                content_hash: declaration.content_hash.clone(),
                version: declaration.version,
                at: declaration.at.clone(),
                wiki_id: declaration.wiki_id.clone(),
                forked: declaration.forked,
                forked_at: declaration.forked_at.clone(),
            })
            .collect();
        let constraints: Vec<ExportConstraintDeclaration> = constraints
            .iter()
            .map(|declaration| ExportConstraintDeclaration {
                entity: declaration.entity,
                type_name: declaration.type_name.clone(),
                property: declaration.property.clone(),
                kind: declaration.kind,
                name: declaration.name.clone(),
                content_hash: declaration.content_hash.clone(),
                version: declaration.version,
                at: declaration.at.clone(),
                wiki_id: declaration.wiki_id.clone(),
                forked: declaration.forked,
                forked_at: declaration.forked_at.clone(),
            })
            .collect();
        let skip = versions.len().saturating_sub(MAX_VERSION_ENTRIES);
        let versions: Vec<ExportVersionEntry> = versions[skip..]
            .iter()
            .map(|entry| ExportVersionEntry {
                version: entry.version,
                op: entry.op.clone(),
                entity: entry.entity,
                name: entry.name.clone(),
                type_name: entry.type_name.clone(),
                property: entry.property.clone(),
                kind: entry.kind.clone(),
                at: entry.at.clone(),
                content_hash: entry.content_hash.clone(),
                wiki_id: entry.wiki_id.clone(),
            })
            .collect();
        Self {
            version,
            registry_schema_version,
            wiki_id: wiki_id.to_string(),
            wiki_term: wiki_term.to_string(),
            definitions: if forked { "inherited" } else { "own" },
            valid,
            errors,
            node_types,
            relationship_types,
            properties,
            constraints,
            counts: ExportOntologyCounts {
                node_types: counts.node_types,
                relationship_types: counts.relationship_types,
                properties: counts.properties,
                constraints: counts.constraints,
            },
            versions,
        }
    }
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
    /// **OW-14/T-OW-49 — the second token.** The wiki's registry version, a
    /// number, **equal** to the `ontology` block's `version` inside one page.
    /// A consumer compares the **pair** `(watermark, ontology_version)`: either
    /// moving means discard and restart. The engine does **not** restart on this
    /// version alone — an annotation write moves no head, so the check is the
    /// consumer's (OW-14's chosen reading; see `docs/specs/wiki-export-review.md`
    /// §3 WX-3's dated amendment).
    pub ontology_version: u64,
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
