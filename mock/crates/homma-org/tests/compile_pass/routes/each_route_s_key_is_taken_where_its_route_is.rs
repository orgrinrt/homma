//! The control of `tests/compile_fail/routes/`: the guard gives a row's key as
//! a writable key of the row's route, a guarded list's key read back from the
//! binding record as one of the list's route and a side of the permission
//! lines as one of the permission route, and each is taken where its own route
//! is.

use homma_org::surface_keys::route::{List, Permission, Row};
use homma_org::surface_keys::{Guarded, KeyRow, RecordedCalls, RecordedList, Writable};

fn a_row_s(_key: Writable<Row>) {}

fn a_list_s(_key: Writable<List>) {}

fn a_permission_s(_key: Writable<Permission>) {}

fn hands(guarded: &Guarded, row: &KeyRow, recorded: &[RecordedList]) {
    if let Ok(key) = guarded.pass(row) {
        a_row_s(key);
    }
    for given in guarded.lists(recorded).unwrap_or_default() {
        a_list_s(given.key().clone());
    }
    for given in guarded
        .permissions(recorded, &RecordedCalls::default())
        .unwrap_or_default()
    {
        a_permission_s(given.key().clone());
    }
}

fn main() {
    let _ = hands;
}
