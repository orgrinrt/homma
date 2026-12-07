//! A printed line's sentences and marks are homma's own, from a closed set,
//! and no text is one: a text leaked to live as long as the program is
//! refused by each of the three with E0308; the control is
//! `tests/compile_pass/a_line_takes_homma_s_own_sentences_and_marks.rs`.

use homma_org::surface_keys::Shown;

fn main() {
    let held: &'static str = String::leak(String::from("a held value"));
    let _said = Shown::line().said(held);
    let _open = Shown::line().open(held);
    let _close = Shown::line().close(held);
}
