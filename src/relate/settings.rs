//! `WIKI-COMPILATION-SETTINGS` — **the opaque per-wiki compilation-settings
//! record** (`docs/specs/wiki-compilation-settings-review.md` revision 2.1, as
//! amended by errata E2).
//!
//! This module owns the **record half only**: the record type, its identity
//! (`(wikiId, settingKey)`, at most one live row), the nine closed structural
//! checks of `WCS-3`, the canonical serialisation and content hash of `WCS-9`
//! (reusing the sibling family's `relate::should::canonical_json` and `fnv1a`
//! shape — **one** canonical form in the engine), and the wire
//! `WikiSettingView`/`SettingsPage` projections.
//!
//! **What it does not do (the refusal, `R-1`/`R-5`):** it never compiles,
//! renders, evaluates, interpolates or executes a setting; it never defaults
//! one; it never reads the host filesystem because of one; and it never relates
//! one to a document, a node, an ontology declaration, a `should` rule, a fact
//! or another wiki (`WCS-4`, `INV-1`…`INV-9`). The engine validates the
//! envelope, never the payload's meaning — the one reach inside `settings` is
//! `WCS-3` row 9's duplicate-member-name refusal, which is a **well-formedness**
//! question about the JSON text (a repeated name is not a value the caller may
//! "mean"), not a semantic one.
//!
//! **Storage class.** A setting is a relate row labelled `:WikiSetting` — the
//! `:Fact`/`:ShouldRule` class (a first-class record keyed by a natural key),
//! never a document node. No eighth native constraint is added
//! (`INIT_CONSTRAINTS` stays 7): the one-live-row invariant is enforced under
//! the store's declaration lock. No `/changes` row is written (`W-6`/`D-3`), so
//! the closed `kind` set stays 21.

use std::collections::HashSet;

use serde::Serialize;
use serde_json::Value;

use crate::relate::should::{canonical_json, fnv1a};
use crate::relate::SpikeError;
use crate::{Authorship, StoreError};

/// `WCS-6`/`D-2` — the canonical `settings` byte cap (`8192`).
pub const SETTINGS_MAX_CANONICAL_BYTES: usize = 8192;

/// `WCS-6`/`D-2` — the live-key cap per wiki (`16`); a retire frees a slot.
pub const SETTINGS_MAX_LIVE: usize = 16;

/// `W-5` — the list's shared `limit`/`offset` bounds.
pub const SETTINGS_LIST_LIMIT_DEFAULT: u64 = 50;
pub const SETTINGS_LIST_LIMIT_MAX: u64 = 100;

/// `WCS-2`/`D-2` — the `schemaVersion` representability bound (`2^31 − 1`).
pub const SETTINGS_SCHEMA_VERSION_MAX: i64 = 2_147_483_647;

// ---------------------------------------------------------------------------
// The record and its wire view (§4.1, `WCS-1`)
// ---------------------------------------------------------------------------

/// One stored `:WikiSetting` row.
#[derive(Debug, Clone, PartialEq)]
pub struct WikiSetting {
    pub wiki_id: String,
    pub setting_key: String,
    /// The **consumer's** schema identifier — opaque to the engine (`WCS-4`
    /// item 3). It is **ownership** (`E2-1`): a different `schemaId` under a
    /// live key is a `409`, never a replace.
    pub schema_id: String,
    /// The **consumer's** schema version — opaque to the engine (`WCS-4` item
    /// 4). It is **content** (`E2-1`): a bump under the same owner is an atomic
    /// replace.
    pub schema_version: i64,
    /// The opaque settings object, parsed from the stored canonical text.
    pub settings: Value,
    pub authorship: Authorship,
    pub caller: String,
    pub created_at: String,
    pub retired_at: Option<String>,
    /// `WCS-8` — the retire's presented authorship, stored verbatim. `§4.1`
    /// types this as `{source, authority} | null` (the A1 record, not the
    /// sibling family's `retiredBy` stamp: a setting's withdrawer is its
    /// authorship, and `caller` is a decode-layer presence check only).
    pub retired_by: Option<Authorship>,
    /// Derived over `(schemaId, schemaVersion, settings)`; never authored.
    pub content_hash: String,
}

impl WikiSetting {
    pub fn view(&self) -> WikiSettingView {
        WikiSettingView {
            wiki_id: self.wiki_id.clone(),
            setting_key: self.setting_key.clone(),
            schema_id: self.schema_id.clone(),
            schema_version: self.schema_version,
            settings: self.settings.clone(),
            authorship: self.authorship,
            caller: self.caller.clone(),
            created_at: self.created_at.clone(),
            retired_at: self.retired_at.clone(),
            retired_by: self.retired_by,
            content_hash: self.content_hash.clone(),
        }
    }
}

/// §4.1 — the `WikiSetting` view. Exactly the eleven fields of the record;
/// `retiredAt`/`retiredBy` are present-and-`null` before retirement.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WikiSettingView {
    pub wiki_id: String,
    pub setting_key: String,
    pub schema_id: String,
    pub schema_version: i64,
    pub settings: Value,
    pub authorship: Authorship,
    pub caller: String,
    pub created_at: String,
    pub retired_at: Option<String>,
    pub retired_by: Option<Authorship>,
    pub content_hash: String,
}

/// `W-5` — the list's `counts`. `counts` describes the **wiki**, not the page
/// and not `includeRetired`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsCounts {
    pub live: u64,
    pub retired: u64,
    pub cap: u64,
    pub total: u64,
}

/// `W-5` — `integrity.duplicateKeys` counts only **violating** rows: a key with
/// more than one **live** row. A retire→re-declare history is conforming.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsIntegrity {
    pub duplicate_keys: u64,
}

/// `W-5` — the `GET /wikis/:id/settings` body.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPage {
    pub wiki_id: String,
    pub settings: Vec<WikiSettingView>,
    pub counts: SettingsCounts,
    pub limit: u64,
    pub offset: u64,
    pub integrity: SettingsIntegrity,
}

/// A `declareWikiSetting` request's inputs (the envelope's `caller` and
/// `authorship` are the A1 record, recorded and never arbitrated — `WCS-8`).
#[derive(Debug, Clone, PartialEq)]
pub struct NewSetting {
    pub setting_key: String,
    pub schema_id: String,
    pub schema_version: i64,
    pub settings: Value,
    pub caller: String,
    pub authorship: Authorship,
}

/// The declaration outcome. `Conflict`/`NotFound` carry the pinned message so a
/// refusal can name the key **without a new `StoreError` variant** (the §11
/// table stays 24) and without inventing a wire code.
#[derive(Debug, Clone, PartialEq)]
pub enum SettingsWriteOutcome<T> {
    Applied { record: T, token: u64 },
    Unchanged { record: T },
    Conflict { message: String },
    NotFound { message: String },
}

// ---------------------------------------------------------------------------
// The canonical form and the hash (`WCS-9`, §4.7)
// ---------------------------------------------------------------------------

/// `WCS-9` item 1 — the canonical serialisation of `settings` is the sibling
/// family's `canonical_json` **reused, not reimplemented**: one canonical form
/// in the engine, exactly as there is one record-key grammar (`WCS-2`).
pub fn settings_canonical(settings: &Value) -> String {
    canonical_json(settings)
}

/// `WCS-9` item 3 — `contentHash = fnv1a(schemaId ‖ 0x1e ‖ decimal(version) ‖
/// 0x1e ‖ canonical(settings))`, rendered as 16 lower-case hex digits. The
/// separators are unambiguous by construction: the grammars exclude every
/// control character and `serde_json` escapes every C0 control inside a
/// canonical string.
pub fn settings_content_hash(schema_id: &str, schema_version: i64, settings: &Value) -> String {
    let preimage = format!(
        "{schema_id}\u{1e}{schema_version}\u{1e}{}",
        settings_canonical(settings)
    );
    fnv1a(preimage.bytes())
}

// ---------------------------------------------------------------------------
// The closed structural checks (`WCS-3`)
// ---------------------------------------------------------------------------

fn validation(message: String) -> SpikeError {
    SpikeError::Store(StoreError::ValidationError(message))
}

/// `WCS-2` row 1 / `WCS-3` row 1 — `settingKey` is **byte-identical** to
/// §14.11's `ruleKey` grammar: `^[a-z][a-z0-9_-]{0,63}$`. A dotted namespace is
/// *not* a key (`emerald.compile.target` is refused); the namespace belongs in
/// `schemaId`.
pub fn validate_setting_key(key: &str) -> Result<(), SpikeError> {
    let mut chars = key.chars();
    let first_ok = matches!(chars.next(), Some(c) if c.is_ascii_lowercase());
    let rest_ok =
        chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
    if !first_ok || !rest_ok || key.len() > 64 {
        return Err(validation(format!(
            "settingKey {key:?} must match ^[a-z][a-z0-9_-]{{0,63}}$"
        )));
    }
    Ok(())
}

/// `WCS-2` row 2 / `WCS-3` row 2 — `schemaId` is
/// `^[a-z][a-z0-9._-]{0,63}$`: dots are legal (a reverse-domain identifier),
/// the **slash is refused** (the version is decomposed into `schemaVersion`).
pub fn validate_schema_id(schema_id: &str) -> Result<(), SpikeError> {
    let mut chars = schema_id.chars();
    let first_ok = matches!(chars.next(), Some(c) if c.is_ascii_lowercase());
    let rest_ok = chars
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '_' || c == '-');
    if !first_ok || !rest_ok || schema_id.len() > 64 {
        return Err(validation(format!(
            "schemaId {schema_id:?} must match ^[a-z][a-z0-9._-]{{0,63}}$ (a slash is refused: \
             the version is schemaVersion, not part of the identifier)"
        )));
    }
    Ok(())
}

/// `WCS-3` row 3 — `schemaVersion` is a JSON **integer** in `[1, 2^31−1]`.
/// `E2-2`: *absent* is a transport refusal (the decode cannot build the args);
/// a **present** value that is not such an integer is this engine check.
pub fn validate_schema_version(raw: &Value) -> Result<i64, SpikeError> {
    let version = raw
        .as_i64()
        .filter(|v| (1..=SETTINGS_SCHEMA_VERSION_MAX).contains(v));
    version.ok_or_else(|| {
        validation(format!(
            "schemaVersion must be an integer in 1..={SETTINGS_SCHEMA_VERSION_MAX}, got {raw}"
        ))
    })
}

/// `WCS-3` row 4 — `settings` is **present** and is a JSON **object**. An array,
/// a string, a number, a boolean, `null` or an absent member is refused;
/// `settings` is never defaulted to `{}` (`INV-6`).
pub fn validate_settings_object(settings: &Value) -> Result<(), SpikeError> {
    if settings.is_object() {
        Ok(())
    } else {
        Err(validation(format!(
            "settings must be a JSON object, got {} (it is never defaulted)",
            match settings {
                Value::Null => "an absent or null member".to_string(),
                other => other.to_string(),
            }
        )))
    }
}

/// `WCS-3` row 5 / `WCS-6` — the **canonical** serialisation is `≤ 8192` bytes.
/// The cap is measured on the very bytes the engine stores and hashes, so a
/// caller can compute it locally and cannot be refused for whitespace or key
/// order it sent.
pub fn validate_settings_size(settings: &Value) -> Result<(), SpikeError> {
    let measured = settings_canonical(settings).len();
    if measured > SETTINGS_MAX_CANONICAL_BYTES {
        return Err(validation(format!(
            "settings serialises to {measured} canonical bytes, which exceeds the \
             {SETTINGS_MAX_CANONICAL_BYTES}-byte cap"
        )));
    }
    Ok(())
}

/// `WCS-3` row 7 — `authorship` is the A1 record and `caller` is a decode-layer
/// presence check; both are typed in the wire decoder, so an absent or
/// ill-formed one is the transport's `400 invalid_envelope` before any engine
/// check runs. This function exists only to state the check's home.
pub fn validate_audit_fields(caller: &str, _authorship: &Authorship) -> Result<(), SpikeError> {
    if caller.is_empty() {
        return Err(validation("caller is required".to_string()));
    }
    Ok(())
}

/// `WCS-3` row 9 / `M-1` — **no object inside `settings` has a duplicate member
/// name.** The JSON parse silently keeps the last value, so without this check
/// the record *would* prune and `WCS-7`'s "never prunes" would be false. The
/// check is **structural**: it scans the JSON **text** and reads no key's
/// meaning.
///
/// **Member names are compared in their DECODED form** (`\"`, `\\`, `\/`, `\b`,
/// `\f`, `\n`, `\r`, `\t`, `\uXXXX` and surrogate pairs resolved, exactly as
/// `serde_json` resolves them). A raw-bytes comparison would be defeated by both
/// spellings of one name: `{"a":1,"\u0061":2}` would be stored as `{"a":2}` —
/// the caller's `1` silently dropped, which is the pruning this row exists to
/// prevent — and an escaped `settings` member (`"\u0073ettings"`) would never arm
/// the scan at all, accepting **every** duplicate under it.
///
/// Returns the dotted path of the containing object and the duplicated name
/// (the message names both, so a nested duplicate is attributable).
pub fn duplicate_member_in_settings(raw: &str) -> Option<(String, String)> {
    let mut scanner = JsonScanner {
        bytes: raw.as_bytes(),
        at: 0,
    };
    scanner.skip_ws();
    let mut path: Vec<String> = Vec::new();
    scanner.scan_value(&mut path)
}

struct JsonScanner<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl JsonScanner<'_> {
    fn skip_ws(&mut self) {
        while matches!(self.bytes.get(self.at), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    /// Scan one JSON value, recording the **first** duplicate member name found
    /// inside an object reached through a `settings` segment.
    fn scan_value(&mut self, path: &mut Vec<String>) -> Option<(String, String)> {
        self.skip_ws();
        match self.bytes.get(self.at).copied() {
            Some(b'{') => self.scan_object(path),
            Some(b'[') => self.scan_array(path),
            Some(b'"') => {
                self.scan_string();
                None
            }
            Some(_) => {
                // A number / literal: consume to the next structural delimiter.
                while let Some(b) = self.bytes.get(self.at).copied() {
                    if matches!(b, b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r') {
                        break;
                    }
                    self.at += 1;
                }
                None
            }
            None => None,
        }
    }

    fn scan_object(&mut self, path: &mut Vec<String>) -> Option<(String, String)> {
        // `H2` — a `HashSet` per object, not a `Vec` + `contains`: the scan is
        // linear in the body's member count instead of quadratic in one object's.
        self.at += 1; // '{'
        let mut seen: HashSet<String> = HashSet::new();
        loop {
            self.skip_ws();
            match self.bytes.get(self.at).copied() {
                Some(b'}') => {
                    self.at += 1;
                    return None;
                }
                Some(b'"') => {}
                _ => return None,
            }
            let name = self.scan_string()?;
            let duplicate = !seen.insert(name.clone());
            if duplicate && path.iter().any(|segment| segment == "settings") {
                return Some((path.join("."), name));
            }
            self.skip_ws();
            if matches!(self.bytes.get(self.at), Some(b':')) {
                self.at += 1;
            } else {
                return None;
            }
            path.push(name);
            if let Some(found) = self.scan_value(path) {
                return Some(found);
            }
            path.pop();
            self.skip_ws();
            match self.bytes.get(self.at).copied() {
                Some(b',') => {
                    self.at += 1;
                }
                Some(b'}') => {
                    self.at += 1;
                    return None;
                }
                _ => return None,
            }
        }
    }

    fn scan_array(&mut self, path: &mut Vec<String>) -> Option<(String, String)> {
        self.at += 1; // '['
        loop {
            self.skip_ws();
            match self.bytes.get(self.at).copied() {
                Some(b']') => {
                    self.at += 1;
                    return None;
                }
                Some(_) => {}
                None => return None,
            }
            if let Some(found) = self.scan_value(path) {
                return Some(found);
            }
            self.skip_ws();
            match self.bytes.get(self.at).copied() {
                Some(b',') => {
                    self.at += 1;
                }
                Some(b']') => {
                    self.at += 1;
                    return None;
                }
                _ => return None,
            }
        }
    }

    /// Consume one string literal and return its **decoded** content. A member
    /// name is one name however it is spelled: `serde_json` resolves `\u0061` to
    /// `a` and `\u0073ettings` to `settings`, so the duplicate comparison and the
    /// `settings` gate below both compare the decoded form (`H1`).
    fn scan_string(&mut self) -> Option<String> {
        if self.bytes.get(self.at) != Some(&b'"') {
            return None;
        }
        self.at += 1;
        let start = self.at;
        loop {
            match self.bytes.get(self.at).copied() {
                Some(b'\\') => self.at += 2,
                Some(b'"') => {
                    // The slice bounds fall on ASCII bytes (`\` and `"`), so it is
                    // valid UTF-8 even when the literal carries a raw non-ASCII
                    // character.
                    let raw = std::str::from_utf8(&self.bytes[start..self.at]).ok()?;
                    self.at += 1;
                    return decode_member_name(raw);
                }
                Some(_) => self.at += 1,
                None => return None,
            }
        }
    }
}

/// Decode a JSON string literal's escapes — `\" \\ \/ \b \f \n \r \t \uXXXX` and
/// surrogate pairs — into the name `serde_json` would build. `None` when an
/// escape is malformed (unreachable from the route: the body already parsed, but
/// this is a public function).
fn decode_member_name(raw: &str) -> Option<String> {
    let chars: Vec<char> = raw.chars().collect();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0;
    while i < chars.len() {
        let current = chars[i];
        i += 1;
        if current != '\\' {
            out.push(current);
            continue;
        }
        let escape = *chars.get(i)?;
        i += 1;
        match escape {
            '"' | '\\' | '/' => out.push(escape),
            'b' => out.push('\u{0008}'),
            'f' => out.push('\u{000C}'),
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            't' => out.push('\t'),
            'u' => {
                let unit = hex4(&chars, i)?;
                i += 4;
                let scalar = if (0xD800..=0xDBFF).contains(&unit) {
                    // A high surrogate is only legal paired with a low one.
                    if chars.get(i) != Some(&'\\') || chars.get(i + 1) != Some(&'u') {
                        return None;
                    }
                    let low = hex4(&chars, i + 2)?;
                    if !(0xDC00..=0xDFFF).contains(&low) {
                        return None;
                    }
                    i += 6;
                    0x1_0000 + ((u32::from(unit) - 0xD800) << 10) + (u32::from(low) - 0xDC00)
                } else if (0xDC00..=0xDFFF).contains(&unit) {
                    // A lone low surrogate.
                    return None;
                } else {
                    u32::from(unit)
                };
                out.push(char::from_u32(scalar)?);
            }
            _ => return None,
        }
    }
    Some(out)
}

/// Four hex digits starting at `at`.
fn hex4(chars: &[char], at: usize) -> Option<u16> {
    let mut value: u16 = 0;
    for offset in 0..4 {
        value = (value << 4) | chars.get(at + offset)?.to_digit(16)? as u16;
    }
    Some(value)
}

/// The one declare-time validation (`WCS-3` rows 1–6; row 9 is the text scan in
/// the route, and row 7 is the decoder's). Returns the validated version.
pub fn validate_new_setting(new: &NewSetting) -> Result<(), SpikeError> {
    validate_setting_key(&new.setting_key)?;
    validate_schema_id(&new.schema_id)?;
    if !(1..=SETTINGS_SCHEMA_VERSION_MAX).contains(&new.schema_version) {
        return Err(validation(format!(
            "schemaVersion must be an integer in 1..={SETTINGS_SCHEMA_VERSION_MAX}, got {}",
            new.schema_version
        )));
    }
    validate_settings_object(&new.settings)?;
    validate_settings_size(&new.settings)?;
    validate_audit_fields(&new.caller, &new.authorship)?;
    Ok(())
}

/// **`H2` — the cheap pre-check the declare route runs *before* the
/// duplicate-name text scan.** Rows 4 (present object) and 5 (the 8 KiB canonical
/// cap) are `O(n)` over the already-decoded value, while the text scan is `O(n)`
/// over the whole body; running the cap first means an authenticated multi-megabyte
/// body is refused **at the cap** instead of being scanned, and the scan only ever
/// sees a settings object that could legally be stored. The two refusals are the
/// ones the store would render anyway (same functions, same pinned messages, same
/// `payload.error` placement), so this reorders work and adds no check.
pub fn precheck_settings(settings: &Value) -> Result<(), StoreError> {
    validate_settings_object(settings).map_err(store_error)?;
    validate_settings_size(settings).map_err(store_error)?;
    Ok(())
}

/// The `StoreError` an engine check carries (the checks here always build one).
fn store_error(error: SpikeError) -> StoreError {
    match error {
        SpikeError::Store(error) => error,
        other => StoreError::ValidationError(other.to_string()),
    }
}
