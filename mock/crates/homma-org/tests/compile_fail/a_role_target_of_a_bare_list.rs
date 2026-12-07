//! A role naming classes holds a class list, never a bare list, so an empty
//! list is no role target: handing one a `Vec` fails with E0308. The control is
//! `tests/compile_pass/the_load_gives_a_role_target_and_a_class_list.rs`.

use homma_org::seats::RoleTarget;

fn main() {
    let _forged = RoleTarget::Classes(Vec::<String>::new());
}
