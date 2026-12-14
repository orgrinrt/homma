//! The control of `tests/compile_fail/places/`: the layout's read of a row's
//! places gives the place the writer takes, and the regen's read of the wrappers
//! of the clone gives the shared file it sweeps.

use homma_api::ContainedPath;
use homma_api::surface_keys::PlaceWriter;
use homma_org::surface_keys::{Layout, ReachedPlace, SharedFile, Wrappers};

fn from_the_layout(layout: &Layout) -> [ReachedPlace; 2] {
    layout.places()
}

fn from_the_regen(dir: &ContainedPath) -> SharedFile {
    Wrappers::read(dir, "CLAUDE_PROJECT_DIR").shared_file()
}

fn handed_to_the_writer<W>(writer: &W, layout: &Layout, set: W::Set)
where
    W: PlaceWriter<Place = ReachedPlace>,
{
    let _ = writer.write(layout.user(), set);
}

fn main() {
    let _ = from_the_layout;
    let _ = from_the_regen;
    let _ = handed_to_the_writer::<NoWriter>;
}

struct NoWriter;

impl PlaceWriter for NoWriter {
    type Error = ();
    type Place = ReachedPlace;
    type Set = ();
    type Shared = SharedFile;
    type Sweep = ();

    fn write(&self, _place: ReachedPlace, _set: ()) -> Result<(), ()> {
        Ok(())
    }

    fn sweep(&self, _file: SharedFile, _sweep: ()) -> Result<(), ()> {
        Ok(())
    }
}
