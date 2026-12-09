//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat check` over tool rows: a row naming a command that runs passes, and one that names
//! none is refused by its id, a host row and a workspace row alike.

mod support;

use support::seats::{content, put, run_git, seat, text};

/// The fixture with the tool rows `rows` added and committed, and a workspace tool `bare`, promoted
/// with the one verb `list`, under `tools/`.
fn with_rows(rows: &str) -> tempfile::TempDir {
    let d = content(None);
    put(d.path(), "registry/tool_rows.toml", rows);
    put(
        d.path(),
        "tools/bare/tool.toml",
        "[tool]\nname = \"bare\"\nsummary = \"a tool\"\nbackend = \"local\"\npromote = true\n\
         [tool.source]\npath = { path = \"tools/bare\" }\n[[tool.commands]]\nname = \"list\"\n\
         summary = \"a verb\"\nrun = \"commands/list\"\n",
    );
    run_git(d.path(), &[
        "add",
        "registry/tool_rows.toml",
        "tools/bare/tool.toml",
    ]);
    run_git(d.path(), &["commit", "-q", "-m", "chore: add tool rows"]);
    d
}

const GOOD: &str = "[[tool]]\nid = \"checks\"\ndescription = \"Checks.\"\nverb = [\"seat\", \
                    \"check\"]\nreach = \"host\"\n\n[[tool]]\nid = \"lists\"\ndescription = \
                    \"Lists.\"\nverb = [\"bare\", \"list\"]\nreach = \"workspace\"\n";

// A control for the two below: it fails under a check that refuses a row that runs, such as one
// comparing every verb to nothing; the tool rows not handed to the check leaves it green.
#[test]
fn rows_naming_a_command_that_runs_pass_the_check() {
    let out = seat(with_rows(GOOD).path(), None, &["check"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
}

// Mutation that fails it: the tool rows not handed to `seat check`, or the check skipping the
// `host` reach.
#[test]
fn a_host_row_naming_no_command_is_refused_naming_its_id() {
    let rows = format!(
        "{GOOD}\n[[tool]]\nid = \"ghost\"\ndescription = \"Runs nothing.\"\nverb = \
         [\"nonesuch\"]\nreach = \"host\"\n"
    );
    let out = seat(with_rows(&rows).path(), None, &["check"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("`ghost`") && text(&out).contains("nonesuch"),
        "{}",
        text(&out)
    );
    assert!(!text(&out).contains("`checks`"), "{}", text(&out));
}

// Mutation that fails it: the tool rows not handed to `seat check`, or the check skipping the
// `workspace` reach.
#[test]
fn a_workspace_row_naming_no_verb_of_its_tool_is_refused_naming_its_id() {
    let rows = format!(
        "{GOOD}\n[[tool]]\nid = \"astray\"\ndescription = \"Runs nothing.\"\nverb = \
         [\"bare\", \"nonesuch\"]\nreach = \"workspace\"\n"
    );
    let out = seat(with_rows(&rows).path(), None, &["check"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("`astray`"), "{}", text(&out));
}
