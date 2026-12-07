//! An entry `[surface] guarded` adds is made only by the read of `[surface]`.
//! Its field is private, so one built by hand is refused with E0423, and it
//! has no `Default`, refused with E0599; the control is
//! `tests/compile_pass/the_config_read_adds_guard_entries.rs`.

use homma_api::AddedEntry;

fn main() {
    let _built = AddedEntry(vec!["a held value".to_string()]);
    let _default = AddedEntry::default();
}
