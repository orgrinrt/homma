//! The control of `tests/compile_fail/given/`: the layout gives a place its set
//! of keys, guarded lists, permission lines and registrations, which only the
//! reads of this crate hand it.

use homma_api::surface_keys::Reachable;
use homma_org::surface_keys::{Layout, PlaceGiven, WrittenBy};

fn given(layout: &Layout, by: WrittenBy) -> PlaceGiven {
    layout.given(
        Reachable::UserSettings,
        Vec::new(),
        Vec::new(),
        Vec::new(),
        by,
    )
}

fn main() {
    let _ = given;
}
