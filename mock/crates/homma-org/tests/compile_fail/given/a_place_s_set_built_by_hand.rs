//! The set a place is given is built only by the reads of this crate. Built
//! by hand it is refused with E0451, its fields private; the control is
//! `tests/compile_pass/given/the_layout_gives_a_place_its_set.rs`.

use homma_org::surface_keys::PlaceGiven;

fn main() {
    let _by_hand = PlaceGiven {
        laid:        Vec::new(),
        lists:       Vec::new(),
        permissions: Vec::new(),
        hooks:       None,
        wrappers:    None,
        whole:       true,
        by:          None,
        kept:        Vec::new(),
    };
}
