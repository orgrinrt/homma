//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which of the three forms a question asked of files is of, told by its shape.

use crate::cli::values::Form;

/// What only an expression holds. A brace is none: a glob holds one as well.
const SIGNS: [char; 7] = ['\\', '^', '$', '|', '(', ')', '+'];

/// Any run of characters, as an expression writes it. A glob writes the star alone, and may write it
/// after a dot, so it is a sign only where the whole reads as an expression.
const ANY: &str = ".*";

/// What a glob holds in one word.
const GLOBS: [char; 3] = ['*', '?', '['];

/// The form of `question`: a pattern where it holds a sign of an expression, by `reads` for the one a
/// glob may hold too; a glob where it is one
/// word that holds a sign of one; prose where it is several words; and a pattern where it is one
/// plain word.
pub fn told(question: &str, reads: impl Fn(&str) -> bool) -> Form {
    let several = question.trim().contains(char::is_whitespace);
    if question.contains(SIGNS) || (question.contains(ANY) && reads(question)) {
        Form::Pattern
    } else if several {
        Form::Prose
    } else if question.contains(GLOBS) {
        Form::Glob
    } else {
        Form::Pattern
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mutation that fails it: any one sign left out of the signs, a brace put among them, or several
    // plain words taken for a pattern.
    #[test]
    fn each_shape_of_question_is_told_as_its_form() {
        for question in [
            "main",
            "foo.rs",
            "a.*b",
            "^use",
            "end$",
            "a|b",
            "fn (main|run)",
            "\\bword",
            "x+",
            "fn main\\(",
        ] {
            assert_eq!(
                told(question, |q| super::super::expression(q).is_ok()),
                Form::Pattern,
                "{question}"
            );
        }
        for question in ["*.rs", "src/*.rs", "*.{rs,toml}", "a?.md", "[ab].md", "**/tests/*", "*.*"]
        {
            assert_eq!(
                told(question, |q| super::super::expression(q).is_ok()),
                Form::Glob,
                "{question}"
            );
        }
        for question in ["where is the lamp lit", "what is foo.rs?", "a * b"] {
            assert_eq!(
                told(question, |q| super::super::expression(q).is_ok()),
                Form::Prose,
                "{question}"
            );
        }
    }
}
