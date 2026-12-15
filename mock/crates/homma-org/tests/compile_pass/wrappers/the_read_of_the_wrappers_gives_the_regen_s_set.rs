//! The control of `tests/compile_fail/wrappers/`: the read of the wrappers
//! homma wrote gives the regen's set of the local file, every registration of
//! it read from the wrappers of the sides the run wrote again, and the sweep
//! of the shared file.

use homma_api::ContainedPath;
use homma_org::surface_keys::{PlaceGiven, SharedSweep, Wrappers};

fn read(dir: &ContainedPath, rewritten: Vec<String>) -> (PlaceGiven, SharedSweep) {
    let read = Wrappers::read(dir, "CLAUDE_PROJECT_DIR");
    (read.local(rewritten), read.shared())
}

fn main() {
    let _ = read;
}
