//! The place writer takes only a key the guard passed. Its field is private,
//! so a writable key built by hand is refused with E0451; the control is
//! `tests/compile_pass/the_guard_gives_a_writable_key.rs`.

use homma_org::surface_keys::route::Row;
use homma_org::surface_keys::{KeyRow, Writable};

fn forged(row: &KeyRow) -> Writable<Row> {
    Writable {
        key: row.key().clone(),
    }
}

fn main() {
    let _ = forged;
}
