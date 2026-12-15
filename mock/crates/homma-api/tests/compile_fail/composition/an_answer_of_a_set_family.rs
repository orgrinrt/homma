//! An answer exists for a keyed family only, so no answer can lift a deny.
//!
//! `Answer` is bounded on `Keyed`, and a set family implements `Union` and not
//! `Keyed`, so naming an answer of one is refused with E0277. The control beside
//! it, `tests/compile_pass/an_answer_of_a_keyed_family.rs`, names an answer of a
//! keyed family and builds.

use homma_api::composition::{Answer, Family, Union};

/// A set family, with a denying side.
struct Lines;

impl Family for Lines {
    const NAME: &'static str = "lines";
}

impl Union for Lines {
    type Item = String;

    const DENIES: bool = true;
}

/// What would lift a deny, if it compiled.
fn lift(_answer: &Answer<Lines>) {}

fn main() {}
