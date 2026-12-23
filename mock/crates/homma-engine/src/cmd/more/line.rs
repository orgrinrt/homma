//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A line of homma built from the declarations, for a choice an answer offers.
//!
//! The command is a type under the trail that reaches it and each flag is a type of the command's
//! own, so the words are the names and spellings the declarations hold, and a flag the command does
//! not declare has no place in its set and does not build.

use std::marker::PhantomData;

use kolli::{Command, Cons, Flag, List, Takes, Trail};
use kolli_args::{FlagKind, FlagSet, Has, OperandSet};

/// The line that runs the command `C`, reached by the trail `P`.
pub struct Line<C, P> {
    flags:    Vec<String>,
    operands: Vec<String>,
    of:       PhantomData<fn() -> (C, P)>,
}

impl<C: Command, P: Trail> Line<C, P>
where
    C::Flags: FlagSet,
    C::Operands: OperandSet,
{
    /// The command named bare.
    #[must_use]
    pub fn new() -> Self {
        const {
            assert!(
                !matches!(P::TRAIL, List::End),
                "a choice is a command under the root: the root's flags are the caller's to give"
            );
        }
        Self {
            flags:    Vec::new(),
            operands: Vec::new(),
            of:       PhantomData,
        }
    }

    /// With the flag `F`, one that takes no value.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the frame's first caller offers no switch")
    )]
    #[must_use]
    pub fn with<F: Flag, I>(mut self) -> Self
    where
        F::Kind: FlagKind,
        C::Flags: Has<F, I>,
    {
        const {
            assert!(
                matches!(<F::Kind as FlagKind>::TAKES, Takes::Nothing),
                "a flag that takes a value is given one"
            );
        }
        self.flags.push(format!("--{}", F::LONG));
        self
    }

    /// With the flag `F` and its value, written onto it: the reader takes no separated value that
    /// opens with a dash.
    #[must_use]
    pub fn with_value<F: Flag, I>(mut self, value: &str) -> Self
    where
        F::Kind: FlagKind,
        C::Flags: Has<F, I>,
    {
        const {
            assert!(
                !matches!(<F::Kind as FlagKind>::TAKES, Takes::Nothing),
                "a flag that takes no value is given none"
            );
        }
        self.flags.push(format!("--{}={value}", F::LONG));
        self
    }

    /// With `word` as the next operand.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the frame's first caller takes no operand")
    )]
    #[must_use]
    pub fn operand(mut self, word: &str) -> Self {
        const {
            assert!(
                !matches!(<C::Operands as OperandSet>::LIST, List::End),
                "the command takes no operand"
            );
        }
        self.operands.push(word.to_string());
        self
    }

    /// The words of the line, the program's name first: the commands from the root down, the flags,
    /// and the operands, after `--` where one of them opens with a dash.
    #[must_use]
    pub fn words(&self) -> Vec<String> {
        let mut words: Vec<String> = <Cons<C, P> as Trail>::TRAIL
            .iter()
            .map(|name| (*name).to_string())
            .collect();
        words.reverse();
        words.extend(self.flags.iter().cloned());
        if self.operands.iter().any(|word| word.starts_with('-')) {
            words.push("--".to_string());
        }
        words.extend(self.operands.iter().cloned());
        words
    }

    /// The line as it is typed into a shell.
    #[must_use]
    pub fn typed(&self) -> String {
        let words: Vec<String> = self.words().iter().map(|word| quoted(word)).collect();
        words.join(" ")
    }
}

/// `word` as a shell reads it back whole: as it is where it holds nothing a shell reads as more than
/// itself, else in single quotes, a single quote inside written `'\''`.
fn quoted(word: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c);
    if !word.is_empty() && word.chars().all(plain) {
        return word.to_string();
    }
    format!("'{}'", word.replace('\'', "'\\''"))
}

#[cfg(test)]
mod tests {
    use kolli::set;

    use super::*;
    use crate::cli::recording::ran;
    use crate::cli::{Homma, sample, what};

    // Mutation that fails it: the trail written nearest first, which gives `sample homma`, or a
    // value put after its flag as a word of its own.
    #[test]
    fn a_line_names_the_commands_from_the_root_and_writes_a_value_onto_its_flag() {
        let line = Line::<sample::Sample, set![Homma]>::new().with_value::<sample::Lines, _>("40");
        assert_eq!(line.words(), ["homma", "sample", "--lines=40"]);
        assert_eq!(line.typed(), "homma sample --lines=40");
    }

    // Mutation that fails it: no `--` before an operand that opens with a dash, which the reader
    // takes for a flag, or a value cut at its space.
    #[test]
    fn a_line_is_read_back_by_the_reader_as_the_words_it_was_built_of() {
        let line = Line::<what::What, set![Homma]>::new()
            .with::<what::NoMock, _>()
            .with_value::<what::Limit, _>("3")
            .operand("-x y")
            .operand("land");
        let words = line.words();
        let after: Vec<&str> = words[1 ..].iter().map(String::as_str).collect();
        let seen = ran(&after);
        assert_eq!(seen.ran, "what");
        assert!(seen.on("no-mock"));
        assert_eq!(seen.one("limit"), Some("3"));
        assert_eq!(seen.all("word"), ["-x y", "land"]);
    }

    // Mutation that fails it: a quote inside a word closed and not opened again, or a `$` or a
    // glob left where a shell expands it, under which the shell hands on other words.
    #[cfg(unix)]
    #[test]
    fn a_typed_line_is_read_back_by_a_shell_as_the_words_it_was_built_of() {
        let line = Line::<what::What, set![Homma]>::new()
            .with_value::<what::Brief, _>("a b's $HOME *")
            .operand("-x y")
            .operand("it's \"so\"");
        let script = format!("printf '%s\\n' {}", line.typed());
        let out = std::process::Command::new("bash")
            .args(["--noprofile", "--norc", "-c", &script])
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let read: Vec<&str> = std::str::from_utf8(&out.stdout).unwrap().lines().collect();
        assert_eq!(read, line.words());
    }

    // Mutation that fails it: a word with a space, a quote or a `$` left bare, which a shell reads
    // as two words, an open string or a variable.
    #[test]
    fn a_word_a_shell_would_read_as_more_than_itself_is_in_single_quotes() {
        assert_eq!(quoted("plain-word_1./x=y"), "plain-word_1./x=y");
        assert_eq!(quoted("two words"), "'two words'");
        assert_eq!(quoted("it's"), "'it'\\''s'");
        assert_eq!(quoted("$HOME"), "'$HOME'");
        assert_eq!(quoted("a*"), "'a*'");
        assert_eq!(quoted(""), "''");
    }
}
