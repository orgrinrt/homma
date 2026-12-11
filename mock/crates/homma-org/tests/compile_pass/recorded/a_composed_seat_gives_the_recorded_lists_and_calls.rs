//! The control of `tests/compile_fail/recorded/`: a composed seat, which only
//! the check makes, gives the guarded lists and the calls the writer is handed.

use homma_org::seats::ComposedSeat;
use homma_org::surface_keys::{RecordedCalls, RecordedList};

fn recorded(seat: &ComposedSeat) -> (Vec<RecordedList>, RecordedCalls) {
    (RecordedList::of_seat(seat), RecordedCalls::of(seat))
}

fn main() {
    let _ = recorded;
}
