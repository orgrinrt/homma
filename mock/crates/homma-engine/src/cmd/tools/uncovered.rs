//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma tools uncovered`: every command a rule names that nothing covers.
//!
//! A command is one of a code span, as a CommonMark reader gives it, of a rule's card or its
//! elaboration, read as a shell call is, whose first word is `homma`, or a path to an executable file
//! under the workspace root. A span that does not read as a call is one command whole, its words its
//! text apart at white space, and one whose first word begins with a quote is no command named. A
//! command is covered where a tool row's command is its first words, or where an allow line or a deny
//! line of a composed seat matches it, as one command of the host's shell tool, through
//! [`homma_org::seats::line_matches`], the one matcher.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::Result;
use homma_api::Workspace;
use homma_core::Config;
use homma_org::modes::Modes;
use homma_org::seats::{Call, ComposedSeat, Rows, line_matches};
use pulldown_cmark::{Event, Parser};

use super::not_offered::{self, Item};
use super::{flags, named};
use crate::cli::{ModesArgs, PrinciplesArgs};
use crate::cmd::{Outcome, rules, seat, skills};

/// The code spans of `text`, as a CommonMark reader gives them: the text a run of backticks
/// encloses, whatever the run's length, across a line break within a paragraph. What a fence or an
/// indented block holds is code of its own and holds no span.
fn spans(text: &str) -> Vec<String> {
    Parser::new(text)
        .filter_map(|event| {
            match event {
                Event::Code(code) => Some(code.into_string()),
                _ => None,
            }
        })
        .collect()
}

/// Whether `word` is a path to an executable file under `root`.
fn executable_under(root: &Path, word: &str) -> bool {
    if !word.contains('/') {
        return false;
    }
    let (Ok(root), Ok(file)) = (root.canonicalize(), root.join(word).canonicalize()) else {
        return false;
    };
    file.starts_with(root) && is_executable(&file)
}

#[cfg(unix)]
fn is_executable(file: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(file).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(file: &Path) -> bool {
    file.is_file()
}

/// Whether `command` is one a rule is asked for: its first word is `homma` or a path to an executable
/// file under `root`, and begins with no quote.
fn is_asked_for(root: &Path, command: &str) -> bool {
    command.split_whitespace().next().is_some_and(|first| {
        !first.starts_with(['"', '\'']) && (first == "homma" || executable_under(root, first))
    })
}

/// Whether the command of `words` begins with the words `homma` and a tool row's verb.
fn run_by_a_row(rows: &Rows, words: &[&str]) -> bool {
    rows.tools().values().any(|t| t.runs(words))
}

/// Whether an allow line or a deny line of one of `seats` matches `command` as one command of the
/// shell tool `shell`.
fn matched_by_a_seat(seats: &[ComposedSeat], shell: &str, command: &str) -> bool {
    let call = Call::shell(shell, command);
    seats.iter().any(|s| {
        s.permission_allow()
            .iter()
            .chain(&s.permission_deny())
            .any(|line| line_matches(line, &call))
    })
}

/// `homma tools uncovered`: one line a command not covered, the rule's name and the command apart
/// by a tab, then one line a `homma` command of a rule or a skill that a seat loading it is not
/// offered ([`not_offered`]), then one line a flag such a command is given that it does not
/// declare ([`flags`]), and exit 1 on any; nothing and exit 0 where every one is covered and
/// offered and names its own flags. The second question reads the principles and the modes where `rules load` reads
/// them, by the options it takes for them. Where the seats or
/// the rows do not compose, the lines `seat check` says, and exit 1; where a command needs a match
/// and `[start] shell_tool` is unset, the one line naming the key, and exit 1.
///
/// # Errors
/// The rules, the principles, the modes, the rows or the organisation cannot be read.
pub fn run(
    cfg: &Config,
    manifest: &Path,
    ws: &Workspace,
    principles: &PrinciplesArgs,
    modes: &ModesArgs,
) -> Result<Outcome> {
    let (rows, seats) = match seat::composed(cfg, manifest, ws, &[])? {
        Ok(composed) => composed,
        Err(lines) => return Ok(said(&lines)),
    };
    let corpus = rules::read_cards(cfg, principles)?;
    let root = &cfg.workspace.path;
    let mut named = BTreeSet::new();
    let mut unset = false;
    for rule in &corpus.rules {
        for span in spans(&rule.card)
            .into_iter()
            .chain(spans(&rule.elaboration))
        {
            for command in named::commands(&span, cfg.start.wrappers()) {
                if !is_asked_for(root, &command) {
                    continue;
                }
                let words: Vec<&str> = command.split_whitespace().collect();
                if run_by_a_row(&rows, &words) {
                    continue;
                }
                let Some(shell) = rows.shell_tool() else {
                    unset = true;
                    continue;
                };
                if !matched_by_a_seat(&seats, shell, &command) {
                    named.insert((rule.name.clone(), command));
                }
            }
        }
    }
    let mut lines: Vec<String> = named
        .into_iter()
        .map(|(rule, command)| format!("{rule}\t{command}"))
        .collect();
    let skills = skills::authored(cfg)?;
    let mut items: Vec<Item<'_>> = corpus
        .rules
        .iter()
        .map(|rule| {
            Item {
                kind:     "rule",
                name:     &rule.name,
                audience: &rule.meta,
                spans:    spans(&rule.card)
                    .into_iter()
                    .chain(spans(&rule.elaboration))
                    .collect(),
            }
        })
        .collect();
    for principle in &corpus.principles {
        items.push(Item {
            kind:     "principle",
            name:     &principle.name,
            audience: &principle.meta,
            spans:    spans(&principle.card)
                .into_iter()
                .chain(spans(&principle.elaboration))
                .collect(),
        });
    }
    for skill in &skills.skills {
        items.push(Item {
            kind:     "skill",
            name:     &skill.name,
            audience: &skill.meta,
            spans:    spans(&skill.template()?),
        });
    }
    // A change of effort that would not keep the cache leaves no mode skill, so no session loads
    // a mode.
    let read = skills::modes(cfg, modes)?;
    let modes = if modes.no_effort { Modes::default() } else { read };
    let mode_names: Vec<String> = modes.modes.iter().map(|m| modes.skill_name(m)).collect();
    for (mode, name) in modes.modes.iter().zip(&mode_names) {
        items.push(Item {
            kind: "mode",
            name,
            audience: &mode.meta,
            spans: spans(&modes.skill_text(mode)?),
        });
    }
    // With the shell tool unset no tool row composes, so no verb is offered and no line needs it.
    lines.extend(not_offered::named(
        &rows,
        &seats,
        rows.shell_tool().unwrap_or_default(),
        cfg.start.wrappers(),
        &items,
    ));
    lines.extend(flags::named(&items, cfg.start.wrappers()));
    if unset {
        lines.push(
            "`[start] shell_tool` is unset, so no command a tool row does not cover is matched"
                .to_string(),
        );
    }
    Ok(said(&lines))
}

/// Print each line and give exit 1 where there is any.
fn said(lines: &[String]) -> Outcome {
    for l in lines {
        println!("{l}");
    }
    if lines.is_empty() { Outcome::Ok } else { Outcome::Exit(1) }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mutation that fails it: a hand reading of backticks in place of the markdown reader, which
    // reads a span of backticks in a fence (the next test) and misses one of double backticks.
    #[test]
    fn a_plain_span_is_the_text_between_two_backticks() {
        assert_eq!(spans("a `x y` b `z`"), ["x y", "z"]);
        assert_eq!(spans("`open\nclose`"), ["open close"]);
        assert_eq!(
            spans("no span here, or `one that never closes"),
            Vec::<String>::new()
        );
    }

    // Mutation that fails it: the spans of a line read inside a fence, which the fence's text is
    // not: it fails with `["a"]`.
    #[test]
    fn a_span_inside_a_fence_is_no_span() {
        assert_eq!(spans("```\nhomma `a` b\n```"), Vec::<String>::new());
        assert_eq!(spans("~~~\nrun `homma b`\n~~~\n\nthen `homma c`"), [
            "homma c"
        ]);
        assert_eq!(spans("    indented `homma d` code"), Vec::<String>::new());
    }

    // Mutation that fails it: only runs of one backtick opening and closing a span, which reads
    // nothing of ``homma a ` b``.
    #[test]
    fn a_span_of_double_backticks_holds_a_single_backtick() {
        assert_eq!(spans("``homma a ` b``"), ["homma a ` b"]);
        assert_eq!(spans("`a``b`"), ["a``b"]);
    }

    // Mutation that fails it: the quote test dropped, so `"homma x"` read as a command beginning
    // with a quote, or the first word read as `homma` by a prefix test.
    #[test]
    fn a_command_whose_first_word_begins_with_a_quote_or_is_not_homma_is_not_asked_for() {
        let root = Path::new(".");
        assert!(is_asked_for(root, "homma a b"));
        assert!(!is_asked_for(root, "\"homma\" a"));
        assert!(!is_asked_for(root, "'homma' a"));
        assert!(!is_asked_for(root, "hommaa a"));
        assert!(!is_asked_for(root, "  "));
    }
}
