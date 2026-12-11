//! The shared settings file the writer sweeps is built only by the regen's read
//! of the wrappers of the clone. Built by hand it is refused with E0423, its
//! field private; the control is
//! `tests/compile_pass/places/the_layout_and_the_regen_give_the_writer_its_places.rs`.

use homma_org::surface_keys::SharedFile;

fn main() {
    let _by_hand = SharedFile(());
}
