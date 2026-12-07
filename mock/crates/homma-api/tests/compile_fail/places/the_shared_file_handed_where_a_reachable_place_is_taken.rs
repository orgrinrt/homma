//! The shared settings file a clone tracks is no place of a surface key: it is
//! a type of its own, which the writer takes only for its sweep, so handing it
//! where a place the generator reaches is taken is refused with E0308. The
//! control is `tests/compile_pass/the_shared_file_handed_to_the_writer_s_sweep.rs`.

use homma_api::{PlaceWriter, SharedSettings};

fn hands_the_shared_file<W: PlaceWriter>(writer: &W, set: W::Set) {
    let _ = writer.write(SharedSettings, set);
}

fn main() {}
