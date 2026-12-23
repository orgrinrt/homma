//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which of the three forms a question asked of files is of, told by its shape.

use crate::cli::values::Form;

/// What only an expression holds, among several words as in one.
const SIGNS: [char; 4] = ['\\', '^', '$', '|'];

/// What is a sign of an expression in one word. Among several a sentence holds them as well.
const SIGNS_OF_A_WORD: [char; 3] = ['(', ')', '+'];

/// Any run of characters, as an expression writes it. A glob writes the star alone, and may write it
/// after a dot, so it is a sign only where the whole reads as an expression.
const ANY: &str = ".*";

/// What a glob holds in one word.
const GLOBS: [char; 3] = ['*', '?', '['];

/// What a glob holds in one word and an expression may: it counts repeats there, and the word reads.
const BRACE: char = '{';

/// The form of `question`: a pattern where it holds a sign of an expression, by `reads` for the one a
/// glob may hold too; prose where it is several words; a glob where it is one word that holds a sign of
/// one, by `reads` for the brace; and a pattern where it is one plain word.
pub fn told(question: &str, reads: impl Fn(&str) -> bool) -> Form {
    let several = question.trim().contains(char::is_whitespace);
    if question.contains(SIGNS)
        || (!several && question.contains(SIGNS_OF_A_WORD))
        || (question.contains(ANY) && reads(question))
    {
        Form::Pattern
    } else if several {
        Form::Prose
    } else if question.contains(GLOBS) || (question.contains(BRACE) && !reads(question)) {
        Form::Glob
    } else {
        Form::Pattern
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mutation that fails it: any one sign left out of the signs, a brace put among them or taken for a
    // glob's where it counts repeats, a sign of a word taken for one among several, or several plain
    // words taken for a pattern. A plain word is a pattern whatever it holds, so a sign of one word is
    // held by one that is a glob's without it, and a sign of several by several.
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
            "foo()",
            "(lantern",
            "[a-z]+",
            "[ab](c",
            "[ab]c)",
            "^a foo",
            "foo called$",
            "a foo|bar",
            "a \\w foo",
            "x{2,3}",
            "fn main\\(",
        ] {
            assert_eq!(
                told(question, |q| super::super::expression(q).is_ok()),
                Form::Pattern,
                "{question}"
            );
        }
        for question in [
            "*.rs",
            "src/*.rs",
            "*.{rs,toml}",
            "a?.md",
            "[ab].md",
            "{a,b}.md",
            "src/{a,b}",
            "**/tests/*",
            "*.*",
        ] {
            assert_eq!(
                told(question, |q| super::super::expression(q).is_ok()),
                Form::Glob,
                "{question}"
            );
        }
        for question in [
            "where is the lamp lit",
            "what is foo.rs?",
            "a * b",
            "where is foo() called",
            "what does foo(bar) do",
            "the C++ side",
            "a {b} c",
        ] {
            assert_eq!(
                told(question, |q| super::super::expression(q).is_ok()),
                Form::Prose,
                "{question}"
            );
        }
    }
}
