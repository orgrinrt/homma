//! A guard entry's levels reach a printed line, so an entry is made only by
//! the read of homma's guarded list and of `[surface] guarded`. Its
//! constructor is not public, so one made from a text is refused with E0624;
//! the control is `tests/compile_pass/the_config_read_adds_guard_entries.rs`.

use homma_org::surface_keys::GuardEntry;

fn main() {
    let _entry = GuardEntry::new(vec!["a held value".to_string()]);
}
