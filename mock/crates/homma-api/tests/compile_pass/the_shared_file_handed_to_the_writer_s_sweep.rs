//! The control of
//! `tests/compile_fail/places/the_shared_file_handed_where_a_reachable_place_is_taken.rs`:
//! the writer takes the shared settings file, of its own type, for its sweep.

use homma_api::PlaceWriter;

fn sweeps_the_shared_file<W: PlaceWriter>(writer: &W, file: W::Shared, sweep: W::Sweep) {
    let _ = writer.sweep(file, sweep);
}

fn main() {
    let _ = sweeps_the_shared_file::<NoWriter>;
}

struct NoWriter;

impl PlaceWriter for NoWriter {
    type Error = ();
    type Place = ();
    type Set = ();
    type Shared = ();
    type Sweep = ();

    fn write(&self, _place: (), _set: ()) -> Result<(), ()> {
        Ok(())
    }

    fn sweep(&self, _file: (), _sweep: ()) -> Result<(), ()> {
        Ok(())
    }
}
