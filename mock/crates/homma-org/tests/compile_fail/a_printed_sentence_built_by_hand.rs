//! A sentence and a mark of a printed line are constants of homma's own, and
//! their field is private, so one built from a text is refused with E0423;
//! the control is
//! `tests/compile_pass/a_line_takes_homma_s_own_sentences_and_marks.rs`.

use homma_org::surface_keys::{Mark, Said};

fn main() {
    let _said = Said("a held value");
    let _mark = Mark("a held value");
}
