//! A side of the permission lines reaches the writer only through the guard.
//! Built by hand, whether as the side itself or as the writable key of the
//! permission route, it is refused with E0451, its fields private; the control
//! is `tests/compile_pass/routes/each_route_s_key_is_taken_where_its_route_is.rs`,
//! which takes the sides the guard gives.

use homma_org::surface_keys::route::{Permission, Side};
use homma_org::surface_keys::{PermissionGiven, Writable};

fn by_hand(key: Writable<Permission>) -> PermissionGiven {
    PermissionGiven {
        key,
        lines: serde_json::Value::Null,
    }
}

fn forged() -> Writable<Permission> {
    Writable {
        key: Side::Deny,
    }
}

fn main() {
    let _ = (by_hand, forged);
}
