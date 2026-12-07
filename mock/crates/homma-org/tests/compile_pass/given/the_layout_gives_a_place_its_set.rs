//! The control of `tests/compile_fail/given/`: the set a place is given is
//! built by the layout, with the guarded lists the guard passed and the
//! registrations the read of the hook rows gave.

use homma_api::surface_keys::Reachable;
use homma_org::surface_keys::{Layout, PlaceGiven};

fn given(layout: &Layout) -> PlaceGiven {
    layout.given(Reachable::UserSettings, Vec::new(), Vec::new())
}

fn main() {
    let _ = given;
}
