//! The control of the role target and the class list cases under
//! `tests/compile_fail/`: the rows the load returns hold a role as a role
//! target, a seat's id or a class list, and a seat's classes as a class list,
//! and reading them builds.

use homma_org::seats::{ClassList, RoleTarget, Rows};

fn first_classes(rows: &Rows) -> Vec<&ClassList> {
    let of_seats = rows.seats().values().map(|s| &s.classes);
    let of_roles = rows.roles().values().filter_map(|r| {
        match &r.target {
            RoleTarget::Seat(_) => None,
            RoleTarget::Classes(c) => Some(c),
        }
    });
    of_seats.chain(of_roles).collect()
}

fn main() {
    let _ = first_classes;
}
