//! The control of
//! `tests/compile_fail/places/the_shared_file_handed_where_a_reachable_place_is_taken.rs`:
//! the writer takes the shared settings file for its sweep.

use homma_api::{PlaceWriter, Reachable, SharedSettings};

fn sweeps_the_shared_file<W: PlaceWriter>(writer: &W, sweep: W::Sweep) {
    let _ = writer.sweep(SharedSettings, sweep);
}

fn main() {
    let _ = sweeps_the_shared_file::<NoWriter>;
}

struct NoWriter;

impl PlaceWriter for NoWriter {
    type Error = ();
    type Set = ();
    type Sweep = ();

    fn write(&self, _place: Reachable, _set: ()) -> Result<(), ()> {
        Ok(())
    }

    fn sweep(&self, _file: SharedSettings, _sweep: ()) -> Result<(), ()> {
        Ok(())
    }
}
