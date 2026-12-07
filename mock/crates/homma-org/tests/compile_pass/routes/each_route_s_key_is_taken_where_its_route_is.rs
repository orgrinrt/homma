//! The control of `tests/compile_fail/routes/`: the guard gives a row's key as
//! a writable key of the row's route and a guarded list's key read back from
//! the binding record as one of the list's route, and each is taken where its
//! own route is.

use homma_org::surface_keys::route::{List, Row};
use homma_org::surface_keys::{Guarded, KeyRow, RecordedList, Writable};

fn a_row_s(_key: Writable<Row>) {}

fn a_list_s(_key: Writable<List>) {}

fn hands(guarded: &Guarded, row: &KeyRow, recorded: &[RecordedList]) {
    if let Ok(key) = guarded.pass(row) {
        a_row_s(key);
    }
    for given in guarded.lists(recorded).unwrap_or_default() {
        a_list_s(given.key().clone());
    }
}

fn main() {
    let _ = hands;
}
