//! A composed seat has no `Deserialize`, which would make one out of any text
//! that no check ran for. Refused with E0277; the control is
//! `tests/compile_pass/the_check_makes_a_composed_seat.rs`.

use homma_org::seats::ComposedSeat;

fn main() {
    let _forged = toml::from_str::<ComposedSeat>("of = \"coord\"\n");
}
