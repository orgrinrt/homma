//! The calls the writer is handed are recorded from a composed seat alone. Items
//! a crate made itself are refused with E0308; the control is
//! `tests/compile_pass/recorded/a_composed_seat_gives_the_recorded_lists_and_calls.rs`.

use homma_org::seats::Items;
use homma_org::surface_keys::RecordedCalls;

fn main() {
    let items: Items<String> = Items::default();
    let _forged = RecordedCalls::of(&items);
}
