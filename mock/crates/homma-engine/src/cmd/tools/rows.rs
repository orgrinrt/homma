//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A tool row of a seat checked against the commands that run.
//!
//! A `host` row names a command when the first word of its verb is a built-in command of homma and
//! the second, where given, a verb of that command's group. A `workspace` row names one when its
//! verb is a tool homma finds and promoted, or `tools run` and a tool homma finds that is not, and the
//! word after the tool, where given, is a verb its descriptor names or the tool has a default command
//! that takes every word. A promoted tool given after `tools run`, an unpromoted tool given bare and a
//! `host` row whose verb begins `tools run` are refused, so a tool has one command; a tool whose
//! descriptor flips its promotion has its row refused until the verb takes the other form. Tools are
//! found by reading, which renki does on unix only, so off unix a `workspace`
//! row is not checked and the check says so.

use std::path::Path;

use clap::CommandFactory;
use homma_org::seats::{Reach, Rows, ToolRow};

use crate::cli::Cli;

/// What the check over the tool rows gave.
pub struct Checked {
    /// One line a row that names no command that runs, naming the row by its id and file.
    pub refused: Vec<String>,
    /// A line saying what was not checked, where something was not.
    pub note:    Option<&'static str>,
}

/// The tool found by its descriptor, as far as the check reads it.
struct Found {
    name:     String,
    promoted: bool,
    verbs:    Vec<String>,
    default:  bool,
}

/// The tools of a workspace.
struct Tools(Vec<Found>);

impl Tools {
    #[cfg(unix)]
    fn at(root: &Path) -> Self {
        Self::of(super::descriptor::discover(root))
    }

    #[cfg(not(unix))]
    fn at(_root: &Path) -> Self {
        Self(Vec::new())
    }

    /// The usable ones among `entries`; a broken descriptor finds no tool.
    #[cfg(unix)]
    fn of(entries: Vec<super::descriptor::Entry>) -> Self {
        use super::descriptor::Entry;
        Self(
            entries
                .into_iter()
                .filter_map(|e| {
                    match e {
                        Entry::Tool(d) => {
                            Some(Found {
                                default:  d.command(&d.name).is_some(),
                                promoted: d.promote,
                                verbs:    d.commands.iter().map(|c| c.name.clone()).collect(),
                                name:     d.name,
                            })
                        },
                        Entry::Broken(_) => None,
                    }
                })
                .collect(),
        )
    }

    fn find(&self, name: &str) -> Option<&Found> {
        self.0.iter().find(|t| t.name == name)
    }
}

/// Every tool row of `rows` that names no command that runs in the workspace at `root`.
pub fn check(root: &Path, rows: &Rows) -> Checked {
    let host = Cli::command();
    let tools = Tools::at(root);
    let mut refused = Vec::new();
    let mut note = None;
    for t in rows.tools().values() {
        if cfg!(not(unix)) && t.reach == Reach::Workspace {
            note = Some(
                "the tool rows of reach `workspace` are not checked against the tools: they run on \
                 renki, which builds on unix only",
            );
        }
        if let Some(why) = refusal(&host, &tools, t) {
            refused.push(format!(
                "the tool `{}` in {} names no command that runs: {why}",
                t.id, t.file
            ));
        }
    }
    Checked {
        refused,
        note,
    }
}

/// Why `t` names no command that runs, none where it does or where its shape is the check of the
/// rows alone.
fn refusal(host: &clap::Command, tools: &Tools, t: &ToolRow) -> Option<String> {
    match t.reach {
        Reach::Host => host_why(host, tools, &t.verb),
        #[cfg(unix)]
        Reach::Workspace => workspace_why(tools, &t.verb),
        #[cfg(not(unix))]
        Reach::Workspace => None,
    }
}

fn host_why(host: &clap::Command, tools: &Tools, words: &[String]) -> Option<String> {
    let first = words.first()?;
    let Some(command) = host.find_subcommand(first) else {
        return Some(format!("`{first}` is no built-in command of homma"));
    };
    let second = words.get(1)?;
    if first == "tools" && second == "run" {
        return Some(
            "`tools run` runs a tool of the workspace, which a row of reach `workspace` names"
                .to_string(),
        );
    }
    let handed = tools
        .find(first)
        .is_some_and(|t| t.verbs.iter().any(|v| v == second));
    if command.find_subcommand(second).is_some() || handed {
        return None;
    }
    Some(format!("`{second}` is no verb of `homma {first}`"))
}

#[cfg(unix)]
fn workspace_why(tools: &Tools, words: &[String]) -> Option<String> {
    let (name, rest, by_run) = match words {
        [a, b, name, rest @ ..] if a == "tools" && b == "run" => (name, rest, true),
        [name, rest @ ..] => (name, rest, false),
        [] => return None,
    };
    let Some(tool) = tools.find(name) else {
        return Some(format!(
            "`{name}` is no tool found under the workspace's tools"
        ));
    };
    if !by_run && !tool.promoted {
        return Some(format!(
            "the tool `{name}` is not promoted, so a bare verb runs nothing; `tools run {name}` \
             runs it"
        ));
    }
    if by_run && tool.promoted {
        return Some(format!(
            "the tool `{name}` is promoted, so it runs as `{name}`, and `tools run` is the form of a \
             tool that is not"
        ));
    }
    let verb = rest.first()?;
    if tool.default || tool.verbs.iter().any(|v| v == verb) {
        return None;
    }
    Some(format!(
        "the tool `{name}` names no verb `{verb}`; its verbs are {}",
        tool.verbs.join(", ")
    ))
}

#[cfg(all(test, unix))]
#[path = "rows_tests.rs"]
mod tests;
