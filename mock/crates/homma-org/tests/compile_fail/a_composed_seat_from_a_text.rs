//! A composed seat has no `From` of a text, which would make one out of a name
//! that no check ran for. Refused with E0277; the control is
//! `tests/compile_pass/the_check_makes_a_composed_seat.rs`.

use homma_org::seats::ComposedSeat;

fn main() {
    let _forged: ComposedSeat = "coord".into();
}
