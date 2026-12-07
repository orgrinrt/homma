//! The set a place is given has no `Default`, which would give a whole set
//! of nothing and take away every key the record holds; it is refused with
//! E0277, and the control is
//! `tests/compile_pass/given/the_layout_gives_a_place_its_set.rs`.

use homma_org::surface_keys::PlaceGiven;

fn main() {
    let _default: PlaceGiven = Default::default();
}
