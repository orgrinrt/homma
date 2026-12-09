//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A tool row is checked against the commands that run: a built-in and a verb of its group, a
//! promoted tool and an unpromoted one run by `tools run`, and the refusal of each that names none.

use clap::CommandFactory;
use homma_org::seats::{Reach, ToolRow};

use super::super::descriptor::{self, Entry};
use super::{Tools, refusal};
use crate::cli::Cli;

/// A descriptor of the tool `name`, promoted or not, with the verbs `verbs`; one named like the tool
/// is its default command.
fn tool(name: &str, promote: bool, verbs: &[&str]) -> Entry {
    let mut text = format!(
        "[tool]\nname = \"{name}\"\nsummary = \"a tool\"\nbackend = \"local\"\npromote = \
         {promote}\n[tool.source]\npath = {{ path = \"tools/{name}\" }}\n"
    );
    for v in verbs {
        text.push_str(&format!(
            "[[tool.commands]]\nname = \"{v}\"\nsummary = \"a verb\"\nrun = \"commands/{v}\"\n"
        ));
    }
    Entry::Tool(descriptor::parse(name, &text).expect("the fixture descriptor reads"))
}

/// `msg` promoted with a default command and `show`, `bare` promoted with `list` only, `quiet` not
/// promoted with `go` only.
fn tools() -> Tools {
    Tools::of(vec![
        tool("msg", true, &["msg", "show"]),
        tool("bare", true, &["list"]),
        tool("quiet", false, &["go"]),
    ])
}

fn row(reach: &str, verb: &[&str]) -> ToolRow {
    ToolRow {
        id:          "a_row".to_string(),
        verb:        verb.iter().map(ToString::to_string).collect(),
        reach:       Reach::read(reach).expect("one of the two reaches of a row"),
        stands_for:  Vec::new(),
        description: "A row.".to_string(),
        file:        "registry/tools.toml".to_string(),
    }
}

fn why(reach: &str, verb: &[&str]) -> Option<String> {
    refusal(&Cli::command(), &tools(), &row(reach, verb))
}

#[test]
fn a_row_of_each_reach_that_names_a_command_that_runs_is_passed() {
    assert_eq!(why("host", &["seat", "check"]), None);
    assert_eq!(why("host", &["seat"]), None);
    assert_eq!(why("workspace", &["bare", "list"]), None);
    assert_eq!(why("workspace", &["tools", "run", "quiet", "go"]), None);
}

// Mutation that fails it: the first word of a host verb not looked at.
#[test]
fn a_host_verb_that_is_no_built_in_is_refused() {
    let line = why("host", &["nonesuch", "check"]).expect("refused");
    assert!(line.contains("`nonesuch`"), "{line}");
}

// Mutation that fails it: the second word of a host verb not looked at.
#[test]
fn a_host_verb_that_is_no_verb_of_its_group_is_refused() {
    let line = why("host", &["seat", "nonesuch"]).expect("refused");
    assert!(
        line.contains("`nonesuch`") && line.contains("`homma seat`"),
        "{line}"
    );
}

#[test]
fn a_workspace_verb_that_is_no_tool_found_is_refused() {
    let line = why("workspace", &["nonesuch", "list"]).expect("refused");
    assert!(line.contains("`nonesuch`"), "{line}");
}

// Mutation that fails it: the second word of a workspace verb not looked at.
#[test]
fn a_workspace_verb_a_descriptor_does_not_name_is_refused() {
    let line = why("workspace", &["bare", "nonesuch"]).expect("refused");
    assert!(
        line.contains("`nonesuch`") && line.contains("list"),
        "{line}"
    );
    assert!(
        why("workspace", &["tools", "run", "bare", "nonesuch"]).is_some(),
        "the same word after `tools run` is as refused"
    );
}

// Mutation that fails it: the promoted flag ignored, which passes the bare verb of a tool that is no
// subcommand of homma.
#[test]
fn an_unpromoted_tool_given_as_a_bare_verb_is_refused_and_run_by_tools_run_is_not() {
    let line = why("workspace", &["quiet", "go"]).expect("refused");
    assert!(
        line.contains("not promoted") && line.contains("tools run quiet"),
        "{line}"
    );
    assert_eq!(why("workspace", &["tools", "run", "quiet", "go"]), None);
}

#[test]
fn a_tool_with_a_default_command_takes_every_word_after_it() {
    assert_eq!(why("workspace", &["msg", "kiosk", "board"]), None);
}
