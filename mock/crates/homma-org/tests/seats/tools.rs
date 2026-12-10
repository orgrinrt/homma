//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The kinds `tool` and `denial`: their rows load with their fields, a class
//! gives them by `tools` and `denies`, and the check refuses every reference
//! to no row and every pair, each by the row's id.

use homma_org::seats::{self, Content, Reach, RecordedRows};
use homma_org::surface_keys::{AllowedForm, DenialReason};

use super::check::{checked, checked_rows};
use super::{CLASSES, SEATS, put, recorded};

/// A class giving the tool `search` and the denial `no_restore`, a seat
/// holding it, and the two rows.
const GOOD: &str = "\
[[tool]]
id = \"search\"
description = \"Searches.\"
verb = [\"search\"]
reach = \"host\"
stands_for = [\"Grep\", \"Glob\"]

[[denial]]
id = \"no_restore\"
reason = \"It overwrites a working tree.\"
instead = \"Copy the tree aside first.\"
words = [\"git\", \"restore\"]
options = [\"--force\"]

[[seat_class]]
id = \"giver\"
description = \"Gives calls.\"
tools = [\"search\"]
denies = [\"no_restore\"]

[[seat]]
id = \"giving\"
description = \"Holds it.\"
classes = [\"giver\"]
";

// Mutation that fails it: a command that is the verb alone, or `runs` taking a command that stops
// short of the row's words, or one that does not begin with `homma`.
#[test]
fn a_tool_row_s_command_is_homma_and_its_verb_and_is_run_by_the_commands_that_begin_with_it() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "registry/seats.toml", SEATS);
    put(d.path(), "registry/calls.toml", GOOD);
    let rows = seats::load(&Content::new(d.path(), Vec::new())).unwrap();
    let tool = &rows.tools()["search"];
    assert_eq!(tool.command(), "homma search");
    assert_eq!(tool.command_words().collect::<Vec<_>>(), [
        "homma", "search"
    ]);
    assert!(tool.runs(&["homma", "search"]));
    assert!(tool.runs(&["homma", "search", "words"]));
    for not in [&["homma"][..], &["search"], &["homma", "sear"], &["x", "homma", "search"], &[]] {
        assert!(!tool.runs(not), "{not:?}");
    }
}

#[test]
fn a_tool_row_and_a_denial_row_load_with_their_fields() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "registry/seats.toml", SEATS);
    put(d.path(), "registry/calls.toml", GOOD);
    let rows = seats::load(&Content::new(d.path(), Vec::new())).unwrap();

    let tool = &rows.tools()["search"];
    assert_eq!(tool.verb, ["search"]);
    assert_eq!(tool.reach, Reach::Host);
    assert_eq!(tool.stands_for, ["Grep", "Glob"]);
    assert_eq!(tool.file, "registry/calls.toml");

    let denial = &rows.denials()["no_restore"];
    assert_eq!(denial.tool, None);
    assert_eq!(
        denial.words.as_deref(),
        Some(&["git".to_string(), "restore".to_string()][..])
    );
    assert_eq!(denial.options, ["--force"]);
    assert_eq!(denial.lines, None);
    let (checked, seats) = checked_rows(GOOD, Some("Bash"), &[]).expect("the rows check");
    let giving = seats
        .iter()
        .find(|s| s.row_id().as_str() == "giving")
        .expect("the seat");
    let recorded: RecordedRows = recorded(&checked, giving);
    let reason: DenialReason = recorded.denial_reason("no_restore").unwrap();
    let form: AllowedForm = recorded.allowed_form("no_restore").unwrap();
    assert_eq!(reason.as_str(), "It overwrites a working tree.");
    assert_eq!(form.as_str(), "Copy the tree aside first.");

    let class = &rows.classes()["giver"];
    assert_eq!(class.tools, ["search"]);
    assert_eq!(class.denies, ["no_restore"]);
}

#[test]
fn homma_s_layer_has_nine_kinds_and_the_class_gains_tools_and_denies() {
    let kinds = seats::kinds().unwrap();
    assert!(kinds.get("tool").is_some() && kinds.get("denial").is_some());
    let class: Vec<String> = kinds
        .get("seat_class")
        .unwrap()
        .fields
        .iter()
        .map(|f| f.name.clone())
        .collect();
    assert!(class.contains(&"tools".to_string()) && class.contains(&"denies".to_string()));
    assert_eq!(seats::homma_kinds().len(), 9, "{:?}", seats::homma_kinds());
}

/// A rows fixture that adds `extra` to the good one's tool and denial and
/// gives them to a seat, and the one refusal's line.
fn refused_with(extra: &str) -> Vec<String> {
    let rows = format!(
        "{extra}\n[[seat_class]]\nid = \"giver\"\ndescription = \"g\"\ntools = [\"search\"]\n\
         denies = [\"no_restore\"]\n[[seat]]\nid = \"giving\"\ndescription = \"h\"\nclasses = \
         [\"giver\"]\n"
    );
    checked(&rows).expect_err("refused")
}

const TOOL: &str = "[[tool]]\nid = \"search\"\ndescription = \"s\"\nverb = [\"search\"]\nreach = \
                    \"host\"\n";

fn denial(body: &str) -> String {
    format!("[[denial]]\nid = \"no_restore\"\nreason = \"r\"\ninstead = \"i\"\n{body}\n")
}

/// Each refusal names the row's id, so a class's check and a row's check are
/// one line each. A mutation that drops the check of the exactly-one rule
/// fails the first three.
#[test]
fn a_denial_with_more_or_fewer_than_one_of_tool_words_and_lines_is_refused_by_its_id() {
    for body in [
        "",
        "tool = \"Bash\"\nwords = [\"git\"]",
        "words = [\"git\"]\nlines = [\"Bash(git *)\"]",
        "tool = \"Bash\"\nlines = [\"Bash(git *)\"]",
    ] {
        let refused = refused_with(&format!("{TOOL}{}", denial(body)));
        assert!(
            refused
                .iter()
                .any(|l| l.contains("no_restore") && l.contains("exactly one")),
            "{body}: {refused:?}"
        );
    }
    // The control: one of them is not refused.
    for body in ["tool = \"Bash\"", "words = [\"git\"]", "lines = [\"Bash(git *)\"]"] {
        checked(&format!(
            "{TOOL}{}\n[[seat_class]]\nid = \"giver\"\ndescription = \"g\"\ntools = \
             [\"search\"]\ndenies = [\"no_restore\"]\n[[seat]]\nid = \"giving\"\ndescription = \
             \"h\"\nclasses = [\"giver\"]\n",
            denial(body)
        ))
        .unwrap_or_else(|e| panic!("{body}: {e:?}"));
    }
}

/// A reach other than the two, or none, is refused at the row's read by the row's id, whichever way
/// it is spelled. A mutation that reads any word as a reach, or none as one, fails the loop; the
/// control reads both.
#[test]
fn a_reach_outside_host_and_workspace_or_none_is_refused_at_the_read_by_the_rows_id() {
    for reach in ["reach = \"elsewhere\"\n", "reach = \"Host\"\n", "reach = \"\"\n", ""] {
        let tool =
            format!("[[tool]]\nid = \"search\"\ndescription = \"s\"\nverb = [\"search\"]\n{reach}");
        let refused = refused_with(&format!("{tool}{}", denial("tool = \"Bash\"")));
        assert!(
            refused
                .iter()
                .any(|l| l.contains("search") && l.contains("`reach`")),
            "{reach:?}: {refused:?}"
        );
    }
    for reach in ["host", "workspace"] {
        let tool = format!(
            "[[tool]]\nid = \"search\"\ndescription = \"s\"\nverb = [\"search\"]\nreach = \
             \"{reach}\"\n"
        );
        let rows = format!(
            "{tool}{}\n[[seat_class]]\nid = \"giver\"\ndescription = \"g\"\ntools = \
             [\"search\"]\ndenies = [\"no_restore\"]\n[[seat]]\nid = \"giving\"\ndescription = \
             \"h\"\nclasses = [\"giver\"]\n",
            denial("tool = \"Bash\"")
        );
        checked(&rows).unwrap_or_else(|e| panic!("{reach}: {e:?}"));
    }
}

#[test]
fn options_beside_tool_or_lines_and_an_empty_words_or_lines_are_refused_by_the_id() {
    for body in [
        "tool = \"Bash\"\noptions = [\"-f\"]",
        "lines = [\"Bash(git *)\"]\noptions = [\"-f\"]",
        "words = []",
        "lines = []",
    ] {
        let refused = refused_with(&format!("{TOOL}{}", denial(body)));
        assert!(
            refused.iter().any(|l| l.contains("no_restore")),
            "{body}: {refused:?}"
        );
    }
}

#[test]
fn two_tool_rows_with_one_verb_or_a_shared_stands_for_entry_are_refused_naming_both() {
    let other = |verb: &str, stands: &str| {
        format!(
            "[[tool]]\nid = \"second\"\ndescription = \"s\"\nverb = [{verb}]\nreach = \
             \"host\"\nstands_for = [{stands}]\n"
        )
    };
    let denial = denial("tool = \"Bash\"");
    let same_verb = refused_with(&format!("{TOOL}{}{denial}", other("\"search\"", "")));
    assert!(
        same_verb
            .iter()
            .any(|l| l.contains("search") && l.contains("second")),
        "{same_verb:?}"
    );
    let first = format!("{TOOL}").replace("reach", "stands_for = [\"Grep\"]\nreach");
    let shared = refused_with(&format!("{first}{}{denial}", other("\"find\"", "\"Grep\"")));
    assert!(
        shared
            .iter()
            .any(|l| l.contains("search") && l.contains("second") && l.contains("Grep")),
        "{shared:?}"
    );
    // The control: distinct verbs and distinct entries pass.
    checked(&format!(
        "{first}{}{denial}[[seat_class]]\nid = \"giver\"\ndescription = \"g\"\ntools = \
         [\"search\"]\ndenies = [\"no_restore\"]\n[[seat]]\nid = \"giving\"\ndescription = \
         \"h\"\nclasses = [\"giver\"]\n",
        other("\"find\"", "\"Glob\"")
    ))
    .unwrap();
}

#[test]
fn a_class_naming_no_tool_or_no_denial_is_refused_by_the_class_and_the_field() {
    for (field, row) in [("tools", "search"), ("denies", "no_restore")] {
        let rows = format!(
            "[[seat_class]]\nid = \"giver\"\ndescription = \"g\"\n{field} = [\"{row}\"]\n[[seat]]\n\
             id = \"giving\"\ndescription = \"h\"\nclasses = [\"giver\"]\n"
        );
        let refused = checked(&rows).expect_err("refused");
        assert!(
            refused
                .iter()
                .any(|l| l.contains("giver") && l.contains(field) && !l.contains(row)),
            "{field}: {refused:?}"
        );
    }
}
