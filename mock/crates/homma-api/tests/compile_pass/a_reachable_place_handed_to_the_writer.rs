//! The control of `tests/compile_fail/places/a_persons_place_handed_to_the_writer.rs`:
//! the writer takes a place of its own type, the one a read of the places gives it.

use homma_api::PlaceWriter;

fn hands_its_own_place<W: PlaceWriter>(writer: &W, place: W::Place, set: W::Set) {
    let _ = writer.write(place, set);
}

fn main() {
    let _ = hands_its_own_place::<NoWriter>;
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
