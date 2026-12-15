//! The control of `tests/compile_fail/a_printed_sentence_made_from_a_text.rs`
//! and `tests/compile_fail/a_printed_sentence_built_by_hand.rs`: a line takes
//! homma's own sentences and marks.

use homma_org::surface_keys::{Mark, Said, Shown};

fn line() -> Shown {
    Shown::line()
        .said(Said::REFUSED)
        .open(Mark::OPEN_PAREN)
        .close(Mark::CLOSE_PAREN_COLON)
}

fn main() {
    let _ = line;
}
