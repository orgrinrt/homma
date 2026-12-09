//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat check` over tool rows: a row naming a command that runs passes, and one that names
//! none is refused by its id, a host row and a workspace row alike.

mod support;

use support::seats::{content, put, run_git, seat, text};

/// A descriptor of the workspace tool `name` under `tools/`, promoted or not, with the one verb
/// `verb`.
fn descriptor(name: &str, promote: bool, verb: &str) -> String {
    format!(
        "[tool]\nname = \"{name}\"\nsummary = \"a tool\"\nbackend = \"local\"\npromote = \
         {promote}\n[tool.source]\npath = {{ path = \"tools/{name}\" }}\n[[tool.commands]]\nname \
         = \"{verb}\"\nsummary = \"a verb\"\nrun = \"commands/{verb}\"\n"
    )
}

/// The fixture with the tool rows `rows` added and committed, a workspace tool `bare`, promoted
/// with the one verb `list`, and one `quiet`, not promoted, with the one verb `go`, under `tools/`.
fn with_rows(rows: &str) -> tempfile::TempDir {
    let d = content(None);
    put(d.path(), "registry/tool_rows.toml", rows);
    put(
        d.path(),
        "tools/bare/tool.toml",
        &descriptor("bare", true, "list"),
    );
    put(
        d.path(),
        "tools/quiet/tool.toml",
        &descriptor("quiet", false, "go"),
    );
    // The command of each verb is a script that answers `--help` and exits 0.
    for (tool, verb) in [("bare", "list"), ("quiet", "go")] {
        let path = d.path().join(format!("tools/{tool}/commands/{verb}"));
        homma_fixture::script(&path, "#!/bin/sh\necho \"usage: $0 [--help]\"\n", 0o755);
    }
    run_git(d.path(), &[
        "add",
        "registry/tool_rows.toml",
        "tools/bare/tool.toml",
        "tools/quiet/tool.toml",
        "tools/bare/commands/list",
        "tools/quiet/commands/go",
    ]);
    run_git(d.path(), &["commit", "-q", "-m", "chore: add tool rows"]);
    d
}

const GOOD: &str = "[[tool]]\nid = \"checks\"\ndescription = \"Checks.\"\nverb = [\"seat\", \
                    \"check\"]\nreach = \"host\"\n\n[[tool]]\nid = \"lists\"\ndescription = \
                    \"Lists.\"\nverb = [\"bare\", \"list\"]\nreach = \"workspace\"\n\n[[tool]]\nid \
                    = \"goes\"\ndescription = \"Goes.\"\nverb = [\"tools\", \"run\", \"quiet\", \
                    \"go\"]\nreach = \"workspace\"\n";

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

// Mutation that fails it: the promoted flag not looked at where a verb begins `tools run`, or a
// `host` row beginning `tools run` read as a verb of its group, which leaves either row passing.
#[test]
fn a_promoted_tool_after_tools_run_and_a_host_row_beginning_tools_run_are_refused_by_their_ids() {
    let rows = format!(
        "{GOOD}\n[[tool]]\nid = \"twice\"\ndescription = \"Two commands.\"\nverb = [\"tools\", \
         \"run\", \"bare\", \"list\"]\nreach = \"workspace\"\n\n[[tool]]\nid = \
         \"hosted\"\ndescription = \"A workspace tool as a built-in.\"\nverb = [\"tools\", \
         \"run\", \"quiet\", \"other\"]\nreach = \"host\"\n"
    );
    let out = seat(with_rows(&rows).path(), None, &["check"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    for refused in ["`twice`", "`hosted`"] {
        assert!(text(&out).contains(refused), "{refused}: {}", text(&out));
    }
    for passing in ["`checks`", "`lists`", "`goes`"] {
        assert!(!text(&out).contains(passing), "{passing}: {}", text(&out));
    }
}

// Mutation that fails it: a tool's promotion read once and kept, or from the row, which leaves the
// row passing after its tool's descriptor flips, or refused after its verb takes the other form.
#[test]
fn a_flipped_promotion_has_its_row_refused_until_the_verb_takes_the_other_form() {
    let d = with_rows(GOOD);
    let out = seat(d.path(), None, &["check"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    // The descriptor of `bare` stops promoting it: its bare row is refused, by its id.
    put(
        d.path(),
        "tools/bare/tool.toml",
        &descriptor("bare", false, "list"),
    );
    run_git(d.path(), &["add", "tools/bare/tool.toml"]);
    run_git(d.path(), &[
        "commit",
        "-q",
        "-m",
        "chore: stop promoting bare",
    ]);
    let out = seat(d.path(), None, &["check"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("`lists`"), "{}", text(&out));
    // The row takes the other form, and passes.
    let rows = GOOD.replace(
        "verb = [\"bare\", \"list\"]",
        "verb = [\"tools\", \"run\", \"bare\", \"list\"]",
    );
    put(d.path(), "registry/tool_rows.toml", &rows);
    run_git(d.path(), &["add", "registry/tool_rows.toml"]);
    run_git(d.path(), &[
        "commit",
        "-q",
        "-m",
        "chore: run bare by tools run",
    ]);
    let out = seat(d.path(), None, &["check"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
}

/// The rows of the content repository at `root`, as `homma tools rows` prints them in json.
fn printed_rows(root: &std::path::Path) -> Vec<serde_json::Value> {
    let out = support::bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["--output", "json", "tools", "rows"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    serde_json::from_slice(&out.stdout).expect("the rows are json")
}

// Mutation that fails it: a row whose verb names a built-in or a tool verb that does not run, which
// exits non-zero where its help is asked, or a row of the fixture left out of the print.
#[test]
fn the_command_of_each_row_of_the_fixture_started_with_its_help_exits_0() {
    let d = with_rows(GOOD);
    let rows = printed_rows(d.path());
    assert_eq!(rows.len(), 3, "{rows:?}");
    for row in &rows {
        let verb: Vec<&str> = row["verb"].as_str().expect("a verb").split(' ').collect();
        // The command of a row is `homma` and its verb, a tool run by `tools run` being one of the
        // verb's words; it is started with the help of its built-in or of its tool's script.
        let help: Vec<&str> = verb.iter().copied().chain(["--help"]).collect();
        let out = support::bin()
            .arg("--config")
            .arg(d.path().join("homma.toml"))
            .args(&help)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{help:?}: {}", text(&out));
        assert!(!out.stdout.is_empty(), "{help:?} printed no help");
    }
}
