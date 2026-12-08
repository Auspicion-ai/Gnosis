//! §5 U4 (`docs/specs/relate-cutover-spec.md`) — the crate-root flip witness.
//!
//! After U4, `gnosis::Store` **is** the relate-backed adapter (`PortStore`) and
//! the legacy engine is only reachable as the `#[doc(hidden)]` differential test
//! oracle `gnosis::LegacyStore` (Q-2). This target pins the flip at the type
//! level (so a future rename cannot silently move the crate-root name back to
//! the legacy store) and smokes the adapter's construction.

use gnosis::{RagStore, Store};

/// Compile-time witness: the crate-root `Store` satisfies the ~50-method
/// `RagStore` seam. Nothing runs; this only has to type-check.
fn assert_rag_store<T: RagStore>() {}
const _: fn() = assert_rag_store::<Store>;

/// Compile-time witness: the crate-root name and `PortStore` are **one type** —
/// the assignment only compiles if the alias resolves to the adapter.
const _: fn() = || {
    let _: gnosis::relate::PortStore = Store::new();
};

#[tokio::test]
async fn the_crate_root_store_name_is_the_relate_adapter() {
    // Construction smoke: `Store::new()` is the adapter's in-memory fixture and
    // reports the adapter's own projections (never the legacy engine's).
    let store = Store::new();
    let status = store.get_engine_status().await;
    assert_eq!(status.durability, "in-memory");
    assert_eq!(status.state, gnosis::EngineState::Unavailable);
    assert!(status.subsystems.store);
    assert!(status.subsystems.graph);
    // The relate handle is the adapter's: a fresh store has committed nothing.
    assert_eq!(store.epoch(), 0);
}
