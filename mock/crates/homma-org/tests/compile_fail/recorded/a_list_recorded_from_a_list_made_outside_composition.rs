//! The guarded lists the writer is handed are recorded from a composed seat
//! alone. A list a crate made itself is refused with E0308; the control is
//! `tests/compile_pass/recorded/a_composed_seat_gives_the_recorded_lists_and_calls.rs`.

use homma_org::seats::ComposedList;
use homma_org::surface_keys::RecordedList;

fn from_a_list(list: &ComposedList) {
    let _forged = RecordedList::of_seat(list);
}

fn main() {
    let _ = from_a_list;
}
