//! The control of `tests/compile_fail/places/a_persons_place_handed_to_the_writer.rs`:
//! the writer takes a place the generator reaches.

use homma_api::{PlaceWriter, Reachable, SharedSettings};

fn hands_a_reachable_place<W: PlaceWriter>(writer: &W, set: W::Set) {
    let _ = writer.write(Reachable::UserSettings, set);
}

fn main() {
    let _ = hands_a_reachable_place::<NoWriter>;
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
