//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The third question of `homma tools uncovered`: a flag a rule, a principle, a skill or a mode
//! gives a command of homma that the command does not declare.
//!
//! Each command of a span is asked, as the verb's other questions take them, and no shell text is
//! read here. The reader is asked, through a handler whose every command does nothing. The unbroken run of
//! words after `homma` that name commands is followed down the declarations, and each later word
//! that opens with a dash is read after those words, alone and with `--help` after it. A flag the
//! reader does not know is refused as unknown before the help is reached, and that refusal is the
//! finding; any other stop is none.

use std::collections::BTreeSet;

use homma_api::Wrapper;
use kolli::{
    Bound,
    Command,
    FlagSet,
    Handler,
    OperandSet,
    Outcome,
    Refusal,
    Runs,
    Shape,
    Stop,
    Trail,
};

use super::named::commands;
use super::not_offered::{Item, runs_homma};
use crate::cli::{self, Homma};

/// A handler that runs nothing, whatever line it is given.
struct Unrun;

impl Handler for Unrun {
    type Out = ();
    type Root = Homma;
}

impl<C: Command, P: Trail> Runs<C, P> for Unrun
where
    C::Flags: FlagSet,
    C::Operands: OperandSet,
{
    fn run<'a>(&mut self, _: Bound<'a, C, P>) {}
}

/// Whether `word` holds a character the shell reads, where the asking of a command stops. A command
/// the reader of a call handed out holds one only in a word kept as written, and a span taken whole
/// wherever its text has one; no shell text is read here. A word in angle brackets, `<name>`, alone
/// or as a flag's value, stands for a word, and its brackets are none.
fn ends_the_command(word: &str) -> bool {
    let value = word
        .strip_prefix('-')
        .and_then(|flag| flag.split_once('='))
        .map_or(word, |(_, value)| value);
    let stands_for_a_word = value.len() > 2 && value.starts_with('<') && value.ends_with('>');
    let read = if stands_for_a_word { &value[1 .. value.len() - 1] } else { word };
    read.contains(['|', '&', ';', '<', '>', '$', '(', ')', '`', '\'', '"'])
}

/// What the command `run` names takes after its flags: how many words before a tail it hands on,
/// where it hands one on, and whether it takes any operand at all.
fn operands_of(run: &[&str]) -> (Option<usize>, bool) {
    let mut line = run.to_vec();
    line.push("--help");
    let Outcome::Err(Stop::Help(help)) = kolli::read(&line, &mut Unrun) else {
        return (None, true);
    };
    let tail = help
        .operands
        .iter()
        .position(|operand| operand.shape == Shape::Handed);
    (tail, help.operands.iter().next().is_some())
}

/// The reader's line for each flag of `command`, a span's text whose first word is `homma`, that
/// the command it names does not declare, in the order they stand.
fn unknown(command: &str) -> Vec<String> {
    let words: Vec<&str> = command.split_whitespace().skip(1).collect();
    let (run, within, named) = cli::down(&words);
    let (tail_after, takes_operands) = operands_of(&run);
    // Under a command that holds commands and takes no operand, a word that names none of them
    // stands for one of them.
    let stands_for_a_command = within.iter().next().is_some() && !takes_operands;
    let mut plain = 0usize;
    let mut found = Vec::new();
    for word in words[named ..].iter().copied() {
        // A tail after an operand starts at the argument after it, whatever that is; a tail that is
        // the first operand starts at the first word that is no flag, so the flags before it are
        // this line's.
        let in_the_tail = tail_after.is_some_and(|before| before > 0 && before == plain);
        if in_the_tail || word == "--" || ends_the_command(word) {
            break;
        }
        if word.starts_with('-') && word != "-" {
            let mut line = run.clone();
            line.extend([word, "--help"]);
            if let Outcome::Err(Stop::Refused(
                refusal @ Refusal::UnknownFlag {
                    ..
                },
            )) = kolli::read(&line, &mut Unrun)
            {
                found.push(crate::screen::refused(&refusal));
            }
            continue;
        }
        // The flags after a word that names a command are that command's, and the words of a tail
        // handed on are whatever takes the tail's.
        if within.iter().any(|c| c.name == word) || tail_after == Some(0) || stands_for_a_command {
            break;
        }
        plain += 1;
    }
    found
}

/// One line a flag of a `homma` command of `items` that its command does not declare: the item's
/// kind and name, the command as written and the reader's line for the flag, apart by tabs. The
/// commands of a span are those the verb's other questions ask, read with `wrappers` off each.
pub(super) fn named(items: &[Item<'_>], wrappers: &[Wrapper]) -> BTreeSet<String> {
    let mut lines = BTreeSet::new();
    for item in items {
        let named = item.spans.iter().flat_map(|span| commands(span, wrappers));
        for command in named.filter(|command| runs_homma(command)) {
            for refusal in unknown(&command) {
                lines.insert(format!(
                    "{}\t{}\t{command}\t{refusal}",
                    item.kind, item.name
                ));
            }
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `command` has a finding, and that each names the flag `flag`.
    fn finds(command: &str, flag: &str) -> bool {
        let found = unknown(command);
        assert!(found.iter().all(|line| line.contains(flag)), "{found:?}");
        !found.is_empty()
    }

    // Mutation that fails it: the lists of the commands above left out, which names the root's
    // `--dir`, or a flag that wants its value taken for one the reader does not know.
    #[test]
    fn a_flag_the_command_or_one_above_it_declares_is_no_finding() {
        assert_eq!(
            unknown("homma tools rows --format json"),
            Vec::<String>::new()
        );
        assert_eq!(
            unknown("homma tools rows --dir /w --format"),
            Vec::<String>::new()
        );
        assert_eq!(
            unknown("homma -vv status --output json"),
            Vec::<String>::new()
        );
        assert_eq!(
            unknown("homma what <words> --limit 3 --no-mock"),
            Vec::<String>::new()
        );
    }

    // Mutation that fails it: nothing asked of the reader, or a refusal of another kind taken for
    // this one.
    #[test]
    fn a_flag_no_command_on_the_trail_declares_is_found_with_the_readers_line() {
        let found = unknown("homma tools rows --fromat json");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("homma: "), "{}", found[0]);
        assert!(found[0].contains("--fromat"), "{}", found[0]);
        assert!(found[0].contains("--format"), "the near miss: {}", found[0]);
        assert!(finds("homma what <words> --bogus", "--bogus"));
        assert!(finds("homma --bogus", "--bogus"));
        assert!(finds("homma status -Z", "-Z"));
    }

    // Mutation that fails it: the asking carried on past a word that ends it, which names the flag
    // of another program, of a tool, of a tail handed on or of a later command.
    #[test]
    fn the_asking_ends_where_the_words_are_no_longer_the_commands_own() {
        // a tool's own word at the root and under a group
        assert!(!finds("homma msg kiosk --bogus", "--bogus"));
        assert!(!finds("homma rules show --bogus", "--bogus"));
        // a tail handed on after its operand, and the flag before the operand asked
        assert!(!finds("homma tools run lint --bogus", "--bogus"));
        assert!(finds("homma tools run --bogus lint", "--bogus"));
        // the shell's words, and an operand written in angle brackets, which is none of them
        assert!(!finds("homma tools | grep -i x", "-i"));
        assert!(!finds("homma status 2>&1 | head -20", "-20"));
        assert!(!finds("homma status; ls -la", "-la"));
        assert!(!finds("homma status && ls -la", "-la"));
        assert!(finds("homma seat offered <seat> --bogus", "--bogus"));
        // after `--` the reader takes no flag, and a lone dash is a value
        assert!(!finds("homma ask -- --bogus", "--bogus"));
        assert!(!finds("homma summarise --brief b - ", "-"));
        // a later command word, whose flags are its own
        assert!(!finds(
            "homma --output json tools rows --fromat json",
            "--fromat"
        ));
        // any character the shell reads, in a span taken whole
        assert!(!finds("homma status $(x) --bogus", "--bogus"));
        assert!(!finds("homma status `x` --bogus", "--bogus"));
        assert!(!finds("homma status (x) --bogus", "--bogus"));
        // a quoted operand, whose words are no flags
        assert!(!finds("homma ask \"why is -x refused\"", "-x"));
        assert!(!finds("homma what 'pass --foo on'", "--foo"));
        // a word that stands for a command of a group that takes no operand
        assert!(!finds("homma tools <verb> --bogus", "--bogus"));
        // which a flag's value before the command is too, so the asking stops a word early there
        assert!(!finds("homma tools --dir /w --bogus", "--bogus"));
        assert!(finds("homma tools --bogus <verb>", "--bogus"));
        // and of a group that hands its word on, whose tail it starts
        assert!(!finds("homma release <verb> --level patch", "--level"));
        // a flag's value in angle brackets is a value, and the asking goes on past it
        assert!(!finds("homma tools rows --format=<fmt>", "--format"));
        assert!(finds("homma tools rows --format=<fmt> --bogus", "--bogus"));
        assert!(finds("homma tools rows --fromat=<fmt>", "--fromat"));
    }

    // Mutation that fails it: the line read through the engine, under which `homma ask -- --help`
    // asks a model and `homma rules -- --help` starts a tool. Every line of these runs a command
    // here, and each returns having done nothing.
    #[test]
    fn a_line_read_for_the_question_runs_nothing() {
        for line in [
            &["ask", "--", "--help"][..],
            &["rules", "--", "--help"],
            &["tools", "run", "lint", "--help"],
            &["hook", "run", "pre-commit"],
            &["status"],
        ] {
            assert!(
                matches!(kolli::read(line, &mut Unrun), Outcome::Ok(())),
                "{line:?}"
            );
        }
    }
}
