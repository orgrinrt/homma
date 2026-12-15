//! The control of `tests/compile_fail/composition/an_answer_of_a_set_family.rs`:
//! an answer of a keyed family builds.

use homma_api::composition::{Answer, Family, Keyed};

/// A keyed family: a text at a named key.
struct Values;

impl Family for Values {
    const NAME: &'static str = "values";
}

impl Keyed for Values {
    type Key = String;
    type Value = String;
}

fn main() {
    let answer: Answer<Values> = Answer::new("model".to_string(), "large".to_string());
    assert_eq!(answer.key(), "model");
    assert_eq!(answer.value(), "large");
}
