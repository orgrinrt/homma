//! The control of `tests/compile_fail/a_writable_key_built_by_hand.rs`: the
//! guard gives a writable key for a row it passes.

use homma_org::surface_keys::{Guarded, KeyRow, Writable};

fn passed(guarded: &Guarded, row: &KeyRow) -> Option<Writable> {
    guarded.pass(row).ok()
}

fn main() {
    let _ = passed;
}
