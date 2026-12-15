//! A writable key carries its route in its type, so a row's key handed where a
//! guarded list's key or a user hook registration is taken is refused with
//! E0308; the control is
//! `tests/compile_pass/routes/each_route_s_key_is_taken_where_its_route_is.rs`.

use homma_org::surface_keys::route::{List, UserHook};
use homma_org::surface_keys::{Guarded, KeyRow, Writable};

fn a_list_s(_key: Writable<List>) {}

fn a_user_hook_s(_key: Writable<UserHook>) {}

fn hands(guarded: &Guarded, row: &KeyRow) {
    if let Ok(key) = guarded.pass(row) {
        a_list_s(key.clone());
        a_user_hook_s(key);
    }
}

fn main() {
    let _ = hands;
}
