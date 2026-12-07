//! The entries `[surface] guarded` adds are taken as the configuration's read
//! gives them, and never as bare levels of text, so a list of texts handed to
//! the guard is refused with E0308; the control is
//! `tests/compile_pass/the_config_read_adds_guard_entries.rs`.

use homma_org::surface_keys::Guarded;

fn main() {
    let _guarded = Guarded::shipped().with_added(&[vec!["a held value".to_string()]]);
}
