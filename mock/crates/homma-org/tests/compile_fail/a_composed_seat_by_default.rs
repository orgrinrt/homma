//! A composed seat has no `Default`, which would be a second constructor that
//! no check ran for. Refused with E0277; the control is
//! `tests/compile_pass/the_check_makes_a_composed_seat.rs`.

use homma_org::seats::ComposedSeat;

fn main() {
    let _forged: ComposedSeat = Default::default();
}
