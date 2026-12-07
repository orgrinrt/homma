//! The control of `tests/compile_fail/a_guard_entry_made_from_a_text.rs` and
//! `tests/compile_fail/guard_entries_added_from_a_text.rs`: the entries the
//! read of `[surface]` gives are added to the guard.

use homma_api::SurfaceConfig;
use homma_org::surface_keys::Guarded;

fn added(surface: &SurfaceConfig) -> Guarded {
    Guarded::shipped().with_added(&surface.guarded)
}

fn main() {
    let _ = added;
}
