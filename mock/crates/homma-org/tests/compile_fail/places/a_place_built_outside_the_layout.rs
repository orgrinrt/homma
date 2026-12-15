//! A place the writer takes is built only by the layout's read of a row's
//! places. Built by hand it is refused with E0451, its field private; the
//! control is
//! `tests/compile_pass/places/the_layout_and_the_regen_give_the_writer_its_places.rs`.

use homma_api::surface_keys::Reachable;
use homma_org::surface_keys::ReachedPlace;

fn main() {
    let _by_hand = ReachedPlace {
        reached: Reachable::UserSettings,
    };
}
