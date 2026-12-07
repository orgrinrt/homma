//! The control of `tests/compile_fail/given/`: the set a place is given is
//! built by the layout, with the guarded lists the guard passed, the
//! registrations the read of the hook rows gave and the clone and the seat a
//! whole write names in the home's record.

use homma_api::surface_keys::Reachable;
use homma_org::surface_keys::{Layout, PlaceGiven, WrittenBy};

fn given(layout: &Layout, by: WrittenBy) -> PlaceGiven {
    layout.given(Reachable::UserSettings, Vec::new(), Vec::new(), by)
}

fn main() {
    let _ = given;
}
