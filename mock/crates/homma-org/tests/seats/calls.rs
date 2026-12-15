//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The calls a seat is given: one set family with a denying side, the lines of
//! each tool row a class offers on the allowing side and the lines of each
//! denial it gives on the denying side, in every form of a denial.

use homma_org::seats::ComposedSeat;

use super::check::{checked, checked_with};

/// Rows giving the tool `search` and `runs`, and one denial of each form, to a
/// seat of one class.
const ROWS: &str = r#"
[[tool]]
id = "search"
description = "Searches."
verb = ["search"]
reach = "host"

[[tool]]
id = "runs"
description = "Runs a tool."
verb = ["tools", "run"]
reach = "host"

[[denial]]
id = "no_restore"
reason = "r"
instead = "i"
words = ["git", "restore"]

[[denial]]
id = "no_verify"
reason = "r"
instead = "i"
words = ["git", "commit"]
options = ["--no-verify"]

[[denial]]
id = "no_fetch"
reason = "r"
instead = "i"
tool = "WebFetch"

[[denial]]
id = "kept"
reason = "r"
instead = "i"
lines = ["Bash(*secret*)", "Edit(/x/**)"]

[[seat_class]]
id = "giver"
description = "Gives calls."
tools = ["search", "runs"]
denies = ["no_restore", "no_verify", "no_fetch", "kept"]

[[seat]]
id = "giving"
description = "Holds it."
classes = ["giver"]
"#;

fn seat(seats: Vec<ComposedSeat>, id: &str) -> ComposedSeat {
    seats
        .into_iter()
        .find(|s| s.row_id().as_str() == id)
        .unwrap_or_else(|| panic!("no seat {id}"))
}

fn keys<V>(m: &std::collections::BTreeMap<String, V>) -> Vec<&str> {
    m.keys().map(String::as_str).collect()
}

#[test]
fn the_lines_of_a_tool_row_are_the_allowed_items_and_those_of_each_form_of_a_denial_the_denied() {
    let seat = seat(checked(ROWS).unwrap(), "giving");
    let calls = seat.calls();
    // One line a tool row, the one that matches the bare command as well.
    assert_eq!(keys(&calls.allowed), [
        "Bash(homma search *)",
        "Bash(homma tools run *)",
    ]);
    assert_eq!(keys(&calls.denied), [
        "Bash(*secret*)",
        "Bash(git commit * --no-verify *)",
        "Bash(git commit * --no-verify)",
        "Bash(git commit --no-verify *)",
        "Bash(git restore *)",
        "Edit(/x/**)",
        "WebFetch",
    ]);
    // Each item carries the class that gave it.
    assert_eq!(calls.allowed["Bash(homma search *)"], ["giver"]);
    assert_eq!(calls.denied["WebFetch"], ["giver"]);
}

#[test]
fn a_line_both_allowed_and_denied_is_written_denied_alone() {
    let rows = format!(
        "{ROWS}
[[denial]]
id = \"no_search\"
reason = \"r\"
instead = \"i\"
lines = [\"Bash(homma search *)\"]

[[seat_class]]
id = \"denier\"
description = \"Denies a line.\"
denies = [\"no_search\"]

[[seat]]
id = \"both\"
description = \"Holds both.\"
classes = [\"giver\", \"denier\"]
"
    );
    let both = seat(checked(&rows).unwrap(), "both");
    let calls = both.calls();
    assert!(!calls.allowed.contains_key("Bash(homma search *)"));
    assert_eq!(calls.denied["Bash(homma search *)"], ["denier"]);
    // The control: the line beside it, which nothing denies, stays allowed.
    assert!(calls.allowed.contains_key("Bash(homma tools run *)"));
    assert!(
        !both
            .permission_allow()
            .contains(&"Bash(homma search *)".to_string())
    );
    assert!(
        both.permission_deny()
            .contains(&"Bash(homma search *)".to_string())
    );
}

#[test]
fn a_seat_s_permission_allow_is_its_lists_allow_lines_and_its_allowed_calls_less_every_denied() {
    let list = r#"{ "permissions": { "allow": ["Read", "Bash(homma search)", "Bash(ls)"] } }"#;
    let rows = ROWS.replace("denies =", "lists = [\"base\"]\ndenies =");
    let seat = seat(
        checked_with(&rows, Some("Bash"), &[("base", list)]).unwrap(),
        "giving",
    );
    let allow = seat.permission_allow();
    assert_eq!(allow, [
        "Bash(homma search *)",
        "Bash(homma search)",
        "Bash(homma tools run *)",
        "Bash(ls)",
        "Read",
    ]);
    assert_eq!(seat.permission_deny(), keys(&seat.calls().denied));
}

// Mutation that fails it: `allows_as` leaving the items of a list, or the key a list lies under,
// out of what it compares fails the cases that differ in one of them; one comparing the order the
// items were written in fails the case that only reorders them.
#[test]
fn a_seat_allows_as_another_when_its_guarded_lists_spell_the_same_lines() {
    let rows = ROWS.replace("denies =", "lists = [\"base\"]\ndenies =");
    let composed = |list: &str| {
        seat(
            checked_with(&rows, Some("Bash"), &[("base", list)]).unwrap(),
            "giving",
        )
    };
    let base = composed(r#"{ "permissions": { "allow": ["Read", "Bash(ls)"] } }"#);
    let reordered = composed(r#"{ "permissions": { "allow": ["Bash(ls)", "Read"] } }"#);
    let other_item = composed(r#"{ "permissions": { "allow": ["Read", "Bash(pwd)"] } }"#);
    let fewer = composed(r#"{ "permissions": { "allow": ["Read"] } }"#);
    let other_key = composed(r#"{ "enabledPlugins": { "a@b": false } }"#);
    assert!(base.allows_as(&base));
    assert!(base.allows_as(&reordered) && reordered.allows_as(&base));
    for different in [&other_item, &fewer, &other_key] {
        assert!(!base.allows_as(different) && !different.allows_as(&base));
    }
}

#[test]
fn a_seat_with_no_class_giving_a_call_has_no_calls() {
    let seats = checked(
        "[[seat_class]]\nid = \"bare\"\ndescription = \"b\"\n[[seat]]\nid = \"bared\"\n\
         description = \"b\"\nclasses = [\"bare\"]\n",
    )
    .unwrap();
    let bared = seat(seats, "bared");
    assert!(bared.calls().allowed.is_empty() && bared.calls().denied.is_empty());
    assert!(bared.permission_allow().is_empty() && bared.permission_deny().is_empty());
}

#[test]
fn a_guarded_list_s_deny_side_under_permissions_is_refused_by_the_list_s_name() {
    let list = r#"{ "permissions": { "allow": ["Read"], "deny": ["Edit"] } }"#;
    let rows = ROWS.replace("denies =", "lists = [\"base\"]\ndenies =");
    let refused = checked_with(&rows, Some("Bash"), &[("base", list)]).expect_err("refused");
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(
        refused[0].contains("`base`") && refused[0].contains("permissions"),
        "{refused:?}"
    );
    // The control: the same list with no deny side passes, and a deny side
    // under another key passes.
    let allow_only = r#"{ "permissions": { "allow": ["Read"] } }"#;
    checked_with(&rows, Some("Bash"), &[("base", allow_only)]).unwrap();
    let elsewhere = r#"{ "enabledPlugins": { "a@b": false } }"#;
    checked_with(&rows, Some("Bash"), &[("base", elsewhere)]).unwrap();
}

#[test]
fn a_row_whose_lines_need_the_shell_tool_is_refused_naming_the_key_where_it_is_unset() {
    let refused = checked_with(ROWS, None, &[]).expect_err("refused");
    for needs in ["search", "runs", "no_restore", "no_verify"] {
        assert!(
            refused
                .iter()
                .any(|l| l.contains(&format!("`{needs}`")) && l.contains("[start] shell_tool")),
            "{needs}: {refused:?}"
        );
    }
    // A denial of a host tool by its name and one of lines need no shell tool.
    for kept in ["no_fetch", "kept"] {
        assert!(
            !refused.iter().any(|l| l.contains(&format!("`{kept}`"))),
            "{kept}: {refused:?}"
        );
    }
    // The control: the key set, nothing is refused.
    checked_with(ROWS, Some("Bash"), &[]).unwrap();
}

/// The permission files the fixtures hold, each by a literal path.
const PERMISSION_FILES: [&str; 2] = [
    include_str!("../fixtures/permissions/wildcards.json"),
    include_str!("../fixtures/permissions/plain.json"),
];

#[test]
fn every_deny_line_a_fixtures_permission_files_hold_is_carried_by_a_denial_of_lines_exactly() {
    for file in PERMISSION_FILES {
        let parsed: serde_json::Value = serde_json::from_str(file).unwrap();
        let mut held: Vec<String> = parsed["permissions"]["deny"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l.as_str().unwrap().to_string())
            .collect();
        assert!(!held.is_empty());
        // The lines are carried by one denial of `lines`, each as a literal
        // string so a quote or a backslash in one is kept as it stands.
        let lines: Vec<String> = held.iter().map(|l| format!("'{l}'")).collect();
        let rows = format!(
            "[[denial]]\nid = \"carried\"\nreason = \"r\"\ninstead = \"i\"\nlines = [{}]\n\
             [[seat_class]]\nid = \"giver\"\ndescription = \"g\"\ndenies = [\"carried\"]\n[[seat]]\n\
             id = \"giving\"\ndescription = \"h\"\nclasses = [\"giver\"]\n",
            lines.join(", ")
        );
        let given = seat(checked(&rows).unwrap(), "giving");
        let first = held[0].clone();
        held.sort();
        assert_eq!(given.permission_deny(), held, "{file}");
        // Nothing narrowed or widened: no allowed call, and each line is
        // given by the class and no other.
        assert!(given.calls().allowed.is_empty());
        assert!(given.calls().denied.values().all(|from| from == &["giver"]));
        // The control: a denial carrying one line fewer does not carry them all.
        let fewer = rows.replacen(&format!("'{first}', "), "", 1);
        assert_ne!(fewer, rows, "{file}");
        let short = seat(checked(&fewer).unwrap(), "giving");
        assert_ne!(short.permission_deny(), held, "{file}");
    }
}

#[test]
fn a_row_no_class_gives_needs_no_shell_tool() {
    let unused = ROWS.replace(
        "tools = [\"search\", \"runs\"]\ndenies = [\"no_restore\", \"no_verify\", \"no_fetch\", \
         \"kept\"]",
        "denies = [\"no_fetch\"]",
    );
    assert_ne!(unused, ROWS);
    checked_with(&unused, None, &[]).unwrap();
}

// Fails where a tool row naming the verb a start runs a removal by is not refused, or where one
// naming another verb of `start` is.
#[test]
fn a_tool_row_naming_the_removal_s_child_verb_is_refused_and_another_start_verb_is_not() {
    for verb in [r#"["start", "removal"]"#, r#"["start", "removal", "x"]"#] {
        let rows = ROWS.replace(r#"verb = ["tools", "run"]"#, &format!("verb = {verb}"));
        assert_ne!(rows, ROWS);
        let refused = checked(&rows).expect_err("refused");
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert!(
            refused[0].contains("the tool `runs`") && refused[0].contains("`homma start removal`"),
            "{refused:?}"
        );
    }
    let wait = ROWS.replace(r#"verb = ["tools", "run"]"#, r#"verb = ["start", "wait"]"#);
    checked(&wait).unwrap();
}

// Mutation: the listing's verb left out of the verbs the check refuses passes both rows; a refusal
// that names the removal's verb for it fails the words. The control, `["start", "show"]`, passes.
#[test]
fn a_tool_row_naming_the_found_listing_s_child_verb_is_refused_and_another_start_verb_is_not() {
    for verb in [r#"["start", "found"]"#, r#"["start", "found", "x"]"#] {
        let rows = ROWS.replace(r#"verb = ["tools", "run"]"#, &format!("verb = {verb}"));
        assert_ne!(rows, ROWS);
        let refused = checked(&rows).expect_err("refused");
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert!(
            refused[0].contains("the tool `runs`") && refused[0].contains("`homma start found`"),
            "{refused:?}"
        );
    }
    let show = ROWS.replace(r#"verb = ["tools", "run"]"#, r#"verb = ["start", "show"]"#);
    checked(&show).unwrap();
}
