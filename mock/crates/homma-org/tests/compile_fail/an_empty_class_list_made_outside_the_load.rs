//! A seat's classes past the load are a list that cannot be empty, and only the
//! load makes one: its constructor is not public, so a call of it from another
//! crate fails with E0624. The control is
//! `tests/compile_pass/the_load_gives_a_role_target_and_a_class_list.rs`.

use homma_org::seats::ClassList;

fn main() {
    let _forged = ClassList::new(Vec::new());
}
