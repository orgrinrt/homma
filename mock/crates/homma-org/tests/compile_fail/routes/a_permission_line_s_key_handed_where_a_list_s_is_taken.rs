//! A permission line has its own route, so the key of a side of the permission
//! lines handed where a guarded list's key is taken, and a guarded list's key
//! handed where a permission line's is, are each refused with E0308; the
//! control is
//! `tests/compile_pass/routes/each_route_s_key_is_taken_where_its_route_is.rs`.

use homma_org::surface_keys::route::{List, Permission};
use homma_org::surface_keys::{ListGiven, PermissionGiven, Writable};

fn a_list_s(_key: Writable<List>) {}

fn a_permission_s(_key: Writable<Permission>) {}

fn hands(permission: &PermissionGiven, list: &ListGiven) {
    a_list_s(permission.key().clone());
    a_permission_s(list.key().clone());
}

fn main() {
    let _ = hands;
}
