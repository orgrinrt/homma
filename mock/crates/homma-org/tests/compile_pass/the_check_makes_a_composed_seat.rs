//! The control of every case under `tests/compile_fail/`: the value the check
//! returns is a composed seat, and taking it builds.

use homma_api::Workspace;
use homma_org::seats::{ComposedSeat, Rows, check};

fn composed(rows: &Rows, ws: &Workspace) -> Vec<ComposedSeat> {
    check(rows, ws, &[]).unwrap_or_default()
}

fn main() {
    let _ = composed;
}
