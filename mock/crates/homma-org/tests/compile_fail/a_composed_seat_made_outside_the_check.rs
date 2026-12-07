//! A composed seat is made by the check and nowhere else, so nothing that takes
//! one can be handed a seat that did not pass. Its constructor is not public: a
//! call of it from another crate fails with E0624. The control is
//! `tests/compile_pass/the_check_makes_a_composed_seat.rs`.

use homma_org::seats::{ComposedSeat, Items, Rows, SeatOf};

fn forge(rows: &Rows) {
    let _forged = ComposedSeat::new(
        SeatOf::Seat("coord".into()),
        rows.seats()["coord"].classes.clone(),
        None,
        None,
        Items::default(),
        std::collections::BTreeMap::new(),
    );
}

fn main() {
    let _ = forge;
}
