//! §7.2 F2 — schemaVersion-aware health serialization.
//! Contract: `docs/specs/engine-wire-contract.md` §9.
//!
//! O5 (`docs/specs/ontology-surface-spec.md` §6.5) adds **one** additive
//! camelCase key, `ontology`. It is a required field of [`HealthReport`] whose
//! value is an **input** to [`health`] — the ontology summary the producer read
//! from the registry, never a default the projection invents. `EngineStatus` and
//! `EngineSubsystems` are untouched.

use serde::{Deserialize, Serialize};

use crate::ontology::OntologyStatus;
use crate::store::{EngineState, EngineStatus, EngineSubsystems};
use crate::wire::envelope::{current_schema_version, ID_FORMAT_OPAQUE_STRING_V1};

/// The wire health report. snake_case **Rust** fields; camelCase top-level wire
/// keys (`schemaVersion` / `idFormat` / `lastError`) via `rename_all`; the
/// inner `subsystems` flags keep their single-word field names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthReport {
    pub schema_version: u32,
    pub id_format: String,
    pub state: EngineState,
    pub version: String,
    pub subsystems: EngineSubsystems,
    pub last_error: Option<String>,
    /// **D-D1 §2.11** — the durability axis: the lowercase strings
    /// `"durable"` | `"in-memory"` | `"disabled"`. A **read-time projection** of
    /// the store's own configured write path + the durable handle's health,
    /// derived beside the six flags in the same read-time manner (no stored mask,
    /// and never inferred from `state`: a DEGRADED healthy store reads
    /// `"durable"`, a READY broken one reads `"disabled"`). The single-word name
    /// is unchanged by the camelCase top-level rename.
    pub durability: String,
    /// **O5 §6.5** — the registry summary `{version, valid, counts}`. The
    /// projection is `health(status, ontology)`: the value is supplied by the
    /// producer and passed through verbatim. An empty registry projects
    /// `{version:0, valid:true, counts:{…0}}`.
    pub ontology: OntologyStatus,
}

/// **D-D1 §2.11 — where the `durability` axis comes from.**
///
/// The axis is a property of the **store** (its configured write path + its
/// durable handle's health), and `get_engine_status` derives it at the same read
/// site as the six capability flags. `EngineStatus`'s own field set is
/// **unchanged** by this unit — the field the unit adds is `HealthReport.durability`
/// — so the read records the derived value against that status value
/// (`record_durability`) and `health` projects it back. Two properties are pinned
/// by doing it this way: **(a)** `health` stays a **faithful projection** — it
/// re-derives nothing and invents nothing (a status no producer emitted carries no
/// record, and reads `"in-memory"`, which is the only value a status with no
/// durable write path can back); **(b)** the axis is **never inferred from
/// `state`** and there is **no stored mask** anywhere (a `DEGRADED` healthy store
/// reads `"durable"`; a `READY` broken one reads `"disabled"`).
pub fn health_with_durability(
    status: &EngineStatus,
    durability: &str,
    ontology: &OntologyStatus,
) -> HealthReport {
    HealthReport {
        schema_version: current_schema_version(),
        id_format: ID_FORMAT_OPAQUE_STRING_V1.to_string(),
        state: status.state,
        version: status.version.clone(),
        subsystems: status.subsystems.clone(),
        last_error: status.last_error.clone(),
        durability: durability.to_string(),
        ontology: ontology.clone(),
    }
}

/// The `durability` value of a read that carries no durable write path: an
/// `EngineStatus` value alone never names one (§2.11's derivation rule), so this
/// is the only value such a read can back.
pub const DURABILITY_IN_MEMORY: &str = "in-memory";

/// Build a `HealthReport` from an `EngineStatus` and the registry summary
/// (§2.11/O5 §6.5). A **faithful projection**: state/version/subsystems/lastError
/// map verbatim (never inventing a `last_error`), `durability` projects the value
/// the read derived from the store's own configured write path + the durable
/// handle's health — the same read-time manner as the six flags, never a stored
/// mask, never inferred from `state` — and `ontology` is the caller's summary,
/// projected verbatim (never a default).
pub fn health(status: &EngineStatus, ontology: &OntologyStatus) -> HealthReport {
    health_with_durability(status, &status.durability, ontology)
}
