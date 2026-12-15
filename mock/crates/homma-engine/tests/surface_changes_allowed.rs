//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface changes` over what a seat is allowed: every seat, and every
//! role naming classes, composed at both commits, each line a seat's lists
//! add or take out listed by the seat exactly as the line is written, each
//! user hook registration added or taken out listed as it is registered, and
//! each role row naming another seat or other classes listed by its id, the
//! list ending on the blessing's words; each route by which they change is
//! listed and refused by `--check` without the list or the words, and a list
//! carried byte for byte lists nothing.

mod support;

use std::path::Path;

use support::seats::{put, run_git, text};
use support::surface::{BLESSING, blessed, checked, edit, over};

/// The lines a seat's composed lists lose when the class `building` and its
/// list are taken off it, one by one, in the order `changes` lists them.
const BUILDING_OFF: [&str; 6] = [
    "taken out enabledPlugins allow fixture-tools@fixture-market",
    "taken out enabledPlugins deny old-tools@fixture-market",
    "taken out permissions allow Bash(make:*)",
    "added permissions allow Bash(rm:*)",
    "taken out permissions allow Edit",
    "taken out permissions deny Bash(rm:*)",
];

/// The lines a seat's composed lists lose when the list `building` is taken
/// off its class alone: the class still denies `Bash(rm:*)`, a denial no list
/// gives, so that line stays denied and is not allowed.
const BUILDING_LIST_OFF: [&str; 4] = [
    "taken out enabledPlugins allow fixture-tools@fixture-market",
    "taken out enabledPlugins deny old-tools@fixture-market",
    "taken out permissions allow Bash(make:*)",
    "taken out permissions allow Edit",
];

/// The lines of the seat `seat` for each of `lines`, `swap` turning each line
/// added into one taken out and back.
fn seat_lines(seat: &str, lines: &[&str], swap: bool) -> Vec<String> {
    lines
        .iter()
        .map(|l| {
            let l = match (swap, l.strip_prefix("added "), l.strip_prefix("taken out ")) {
                (true, Some(rest), _) => format!("taken out {rest}"),
                (true, _, Some(rest)) => format!("added {rest}"),
                _ => (*l).to_string(),
            };
            format!("{seat} {l}")
        })
        .collect()
}

/// `homma surface changes HEAD~1..HEAD` over `root`, which must succeed.
fn listed(root: &Path) -> String {
    let out = over(root, &["changes", "HEAD~1..HEAD"]);
    assert!(out.status.success(), "{}", text(&out));
    text(&out)
}

/// The change staged by `change` over the blessed fixture: `--check` refuses a
/// message without `lines`, printing each, and one ending on the blessing's
/// words without them; it passes one carrying them and ending on the words;
/// and once committed, `changes` lists exactly `lines` and then the words.
/// `{root}` in a line stands for the workspace's root, under which a user
/// hook registration's command is made absolute as it is registered.
fn held(change: impl Fn(&Path), lines: &[String]) {
    held_over(blessed(), change, lines);
}

/// [`held`] over the fixture `d`, already committed.
fn held_over(d: tempfile::TempDir, change: impl Fn(&Path), lines: &[String]) {
    let root = d.path().display().to_string();
    let lines: Vec<String> = lines.iter().map(|l| l.replace("{root}", &root)).collect();
    change(d.path());
    run_git(d.path(), &["add", "."]);
    let out = checked(d.path(), &format!("feat: a change\n\n{BLESSING}\n"));
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    for line in &lines {
        assert!(
            text(&out).lines().any(|l| l == line),
            "{line}: {}",
            text(&out)
        );
    }
    let list = lines.join("\n");
    let out = checked(d.path(), &format!("feat: a change\n\n{list}\n"));
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let out = checked(
        d.path(),
        &format!("feat: a change\n\n{list}\n\n{BLESSING}\n"),
    );
    assert!(out.status.success(), "{}", text(&out));
    run_git(d.path(), &["commit", "-qm", "a change"]);
    let said = listed(d.path());
    let got: Vec<&str> = said.lines().collect();
    let mut owed: Vec<&str> = lines.iter().map(String::as_str).collect();
    owed.push(BLESSING);
    assert_eq!(got, owed, "{said}");
}

#[test]
fn a_line_of_a_list_file_is_listed_by_each_seat_it_reaches_and_refused_without_the_list() {
    held(
        |root| edit(root, "lists/base.json", "\"Grep\",", "\"Grep\", \"Glob\","),
        &seat_lines("builder_seat", &["added permissions allow Glob"], false),
    );
}

#[test]
fn a_line_of_a_denial_row_a_class_gives_is_listed_by_each_seat_it_reaches_and_refused_without_the_list()
 {
    // Fails if `changes` takes a seat's permission lines from its lists alone:
    // a denial row's lines lie in no list file.
    held(
        |root| {
            edit(
                root,
                "registry/classes.toml",
                "denies = [\"no_etc_write\"]",
                "denies = [\"no_etc_write\", \"no_usr_write\"]",
            );
            edit(
                root,
                "registry/classes.toml",
                "[[seat_class]]\nid = \"building\"",
                "[[denial]]\nid = \"no_usr_write\"\nreason = \"The user directory is not written.\"\ninstead = \"Write under the working tree.\"\nlines = [\"Write(/usr/**)\"]\n\n[[seat_class]]\nid = \"building\"",
            );
        },
        &seat_lines(
            "builder_seat",
            &["added permissions deny Write(/usr/**)"],
            false,
        ),
    );
}

#[test]
fn a_class_s_lists_changed_are_listed_and_refused_without_the_list() {
    held(
        |root| {
            edit(
                root,
                "registry/classes.toml",
                "lists = [\"base\", \"building\"]",
                "lists = [\"base\"]",
            );
        },
        &seat_lines("builder_seat", &BUILDING_LIST_OFF, false),
    );
}

#[test]
fn a_seat_s_classes_changed_are_listed_and_refused_without_the_list() {
    held(
        |root| {
            edit(
                root,
                "registry/classes.toml",
                "classes = [\"building\", \"reading\"]",
                "classes = [\"reading\"]",
            );
        },
        &seat_lines("builder_seat", &BUILDING_OFF, false),
    );
}

/// A role naming classes, committed over the blessed fixture.
const FORMER: &str =
    "\n[[role]]\nid = \"former\"\ndescription = \"Forms a seat.\"\nclasses = [\"reading\"]\n";

#[test]
fn a_role_s_classes_changed_are_listed_by_the_role_and_refused_without_the_list() {
    held(
        |root| {
            let mut was = std::fs::read_to_string(root.join("registry/classes.toml")).unwrap();
            was.push_str(FORMER);
            put(root, "registry/classes.toml", &was);
            run_git(root, &["commit", "-qam", "a role naming classes"]);
            edit(
                root,
                "registry/classes.toml",
                "classes = [\"reading\"]\n",
                "classes = [\"reading\", \"building\"]\n",
            );
        },
        &[seat_lines("former", &BUILDING_OFF, true), vec![
            "former now names other classes".to_string(),
        ]]
        .concat(),
    );
}

/// A seat of the class `reading` alone, committed over the blessed fixture.
const READER: &str =
    "\n[[seat]]\nid = \"reader_seat\"\ndescription = \"Reads.\"\nclasses = [\"reading\"]\n";

#[test]
fn a_role_row_naming_another_seat_is_listed_by_its_id_and_refused_without_the_list() {
    let d = blessed();
    let mut was = std::fs::read_to_string(d.path().join("registry/classes.toml")).unwrap();
    was.push_str(READER);
    put(d.path(), "registry/classes.toml", &was);
    run_git(d.path(), &["commit", "-qam", "a second seat"]);
    edit(
        d.path(),
        "registry/classes.toml",
        "seat = \"builder_seat\"",
        "seat = \"reader_seat\"",
    );
    run_git(d.path(), &["add", "registry/classes.toml"]);
    let line = "builder now names another seat";
    let out = checked(d.path(), &format!("feat: a change\n\n{BLESSING}\n"));
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).lines().any(|l| l == line), "{}", text(&out));
    let out = checked(
        d.path(),
        &format!("feat: a change\n\n{line}\n\n{BLESSING}\n"),
    );
    assert!(out.status.success(), "{}", text(&out));
    run_git(d.path(), &["commit", "-qm", "a change"]);
    let said = listed(d.path());
    let got: Vec<&str> = said.lines().collect();
    assert_eq!(got, [line, BLESSING], "{said}");
}

#[test]
fn every_field_of_a_user_hook_row_changed_alone_is_listed_and_refused_without_the_list() {
    let watch = "on PreToolUse for Bash runs {root}/scripts/watch";
    let greet = "on SessionStart runs {root}/scripts/greet '--quiet' 'it'\\''s here' timeout";
    let cases: [(&str, &str, Vec<String>); 6] = [
        ("run = \"scripts/watch\"", "run = \"scripts/look\"", vec![
            added("on PreToolUse for Bash runs {root}/scripts/look"),
            taken_out(watch),
        ]),
        ("matcher = \"Bash\"", "matcher = \"Edit\"", vec![
            taken_out(watch),
            added("on PreToolUse for Edit runs {root}/scripts/watch"),
        ]),
        (
            "args = [\"--quiet\", \"it's here\"]",
            "args = [\"--quiet\"]",
            vec![
                added("on SessionStart runs {root}/scripts/greet '--quiet' timeout 30"),
                taken_out(&format!("{greet} 30")),
            ],
        ),
        (
            "handler = { timeout = 30 }",
            "handler = { timeout = 31 }",
            vec![taken_out(&format!("{greet} 30")), added(&format!("{greet} 31"))],
        ),
        (
            "[[agent.hooks.PreToolUse]]",
            "[[agent.hooks.PostToolUse]]",
            vec![added("on PostToolUse for Bash runs {root}/scripts/watch"), taken_out(watch)],
        ),
        (
            "place = \"user\"\nmatcher = \"Bash\"",
            "place = \"project\"\nmatcher = \"Bash\"",
            vec![taken_out(watch)],
        ),
    ];
    for (from, to, lines) in cases {
        held(|root| edit(root, "homma.toml", from, to), &lines);
    }
}

/// The line of a user hook registration added, as it is registered.
fn added(registration: &str) -> String {
    format!("user hook registration added {registration}")
}

/// The line of a user hook registration taken out, as it was registered.
fn taken_out(registration: &str) -> String {
    format!("user hook registration taken out {registration}")
}

#[test]
fn a_user_hook_row_added_in_a_tracked_layer_is_listed_and_refused_without_the_list() {
    held(
        |root| {
            put(
                root,
                "homma.local.toml",
                "[[agent.hooks.Stop]]\nplace = \"user\"\nrun = \"scripts/late\"\n",
            );
        },
        &[added("on Stop runs {root}/scripts/late")],
    );
}

#[test]
fn a_list_carried_byte_for_byte_in_another_order_lists_nothing() {
    let d = blessed();
    edit(
        d.path(),
        "lists/base.json",
        "[\"Read\", \"Grep\", \"Bash(rm:*)\"]",
        "[\"Grep\", \"Bash(rm:*)\", \"Read\"]",
    );
    run_git(d.path(), &["commit", "-qam", "the same lines"]);
    assert_eq!(listed(d.path()).trim(), "");
}

/// The tool row the calls fixture gives the class `building`.
const CHECKS: &str = "[[tool]]\nid = \"checks\"\ndescription = \"Checks.\"\nverb = [\"seat\", \
                      \"check\"]\nreach = \"host\"\n\n";

/// The denial of a host tool the calls fixture gives the class `reading`.
const FETCH: &str = "[[denial]]\nid = \"no_fetch\"\nreason = \"Fetching is off.\"\ninstead = \
                     \"Ask for the page.\"\ntool = \"WebFetch\"\n\n";

/// The fixture with `[start] shell_tool` set, the tool row `checks` given by the class `building`,
/// a denial of leading words and one option given by it, and a denial of a host tool given by the
/// class `reading`, committed.
fn with_calls() -> tempfile::TempDir {
    let d = blessed();
    let root = d.path();
    edit(
        root,
        "homma.toml",
        "[session]",
        "[start]\nshell_tool = \"Bash\"\n\n[session]",
    );
    edit(
        root,
        "registry/classes.toml",
        "[[seat_class]]\nid = \"building\"",
        &format!(
            "{CHECKS}{FETCH}[[denial]]\nid = \"no_reset\"\nreason = \"A reset loses work.\"\n\
             instead = \"Make a branch.\"\nwords = [\"git\", \"reset\"]\noptions = \
             [\"--hard\"]\n\n[[seat_class]]\nid = \"building\""
        ),
    );
    edit(
        root,
        "registry/classes.toml",
        "denies = [\"no_rm\"]",
        "denies = [\"no_rm\", \"no_reset\"]\ntools = [\"checks\"]",
    );
    edit(
        root,
        "registry/classes.toml",
        "denies = [\"no_etc_write\"]",
        "denies = [\"no_etc_write\", \"no_fetch\"]",
    );
    run_git(root, &["commit", "-qam", "the calls"]);
    d
}

/// A case of an edit to the rows: the edits made, each the text it replaces and its replacement,
/// and the lines the change is listed by.
type EditCase<'a> = (&'a [(&'a str, &'a str)], &'a [&'a str]);

// Mutation that fails it: `of_seat` leaving the seat's allowed calls out of the lines it compares
// fails the tool row cases, which list none.
#[test]
fn a_tool_row_added_taken_out_or_changed_is_listed_by_its_line_and_refused_without_the_list() {
    let given = "[[tool]]\nid = \"given\"\ndescription = \"Given.\"\nverb = [\"seat\", \
                 \"given\"]\nreach = \"host\"\n\n[[seat_class]]\nid = \"building\"";
    let cases: [EditCase<'_>; 3] = [
        (
            &[
                ("tools = [\"checks\"]", "tools = [\"checks\", \"given\"]"),
                ("[[seat_class]]\nid = \"building\"", given),
            ],
            &["added permissions allow Bash(homma seat given *)"],
        ),
        (&[("tools = [\"checks\"]\n", ""), (CHECKS, "")], &[
            "taken out permissions allow Bash(homma seat check *)",
        ]),
        (
            &[(
                "verb = [\"seat\", \"check\"]",
                "verb = [\"seat\", \"given\"]",
            )],
            &[
                "taken out permissions allow Bash(homma seat check *)",
                "added permissions allow Bash(homma seat given *)",
            ],
        ),
    ];
    for (edits, lines) in cases {
        calls_held(edits, lines);
    }
}

/// [`held_over`] the calls fixture with `edits` made in its rows, listing the lines `lines` of the
/// seat `builder_seat`.
fn calls_held(edits: &[(&str, &str)], lines: &[&str]) {
    held_over(
        with_calls(),
        |root| {
            for (from, to) in edits {
                edit(root, "registry/classes.toml", from, to);
            }
        },
        &seat_lines("builder_seat", lines, false),
    );
}

/// The calls fixture with `edits` made in its rows and committed: `changes` lists nothing.
fn calls_nothing(edits: &[(&str, &str)]) {
    let d = with_calls();
    for (from, to) in edits {
        edit(d.path(), "registry/classes.toml", from, to);
    }
    run_git(d.path(), &["commit", "-qam", "the rows changed"]);
    assert_eq!(listed(d.path()).trim(), "", "{edits:?}");
}

// Mutation that fails it: `of_seat` leaving the seat's denied calls out of the lines it compares
// fails every case, none of them being listed.
#[test]
fn each_field_of_a_denial_that_alters_its_lines_changed_alone_is_listed_and_refused_without_the_list()
 {
    let cases: [EditCase<'_>; 4] = [
        (
            &[(
                "lines = [\"Write(/etc/**)\"]",
                "lines = [\"Write(/var/**)\"]",
            )],
            &[
                "taken out permissions deny Write(/etc/**)",
                "added permissions deny Write(/var/**)",
            ],
        ),
        (&[("tool = \"WebFetch\"", "tool = \"WebSearch\"")], &[
            "taken out permissions deny WebFetch",
            "added permissions deny WebSearch",
        ]),
        (
            &[(
                "words = [\"git\", \"reset\"]",
                "words = [\"git\", \"clean\"]",
            )],
            &[
                "added permissions deny Bash(git clean * --hard *)",
                "added permissions deny Bash(git clean * --hard)",
                "added permissions deny Bash(git clean --hard *)",
                "taken out permissions deny Bash(git reset * --hard *)",
                "taken out permissions deny Bash(git reset * --hard)",
                "taken out permissions deny Bash(git reset --hard *)",
            ],
        ),
        (&[("options = [\"--hard\"]", "options = [\"--force\"]")], &[
            "added permissions deny Bash(git reset * --force *)",
            "added permissions deny Bash(git reset * --force)",
            "taken out permissions deny Bash(git reset * --hard *)",
            "taken out permissions deny Bash(git reset * --hard)",
            "added permissions deny Bash(git reset --force *)",
            "taken out permissions deny Bash(git reset --hard *)",
        ]),
    ];
    for (edits, lines) in cases {
        calls_held(edits, lines);
    }
}

// Mutation that fails it: `of_seat` leaving the seat's denied calls out of the lines it compares
// fails it, the line of the denial taken out not being listed.
#[test]
fn a_denial_row_taken_out_with_its_class_s_reference_is_listed_and_refused_without_the_list() {
    calls_held(
        &[(FETCH, ""), ("\"no_etc_write\", \"no_fetch\"", "\"no_etc_write\"")],
        &["taken out permissions deny WebFetch"],
    );
}

// Mutation that fails it: each deny line of a denial spelled with its reason after it fails it,
// the lines of the denial then differing between the two sides.
#[test]
fn a_denial_s_reason_or_form_changed_alone_or_together_lists_nothing() {
    for edits in [
        &[(
            "reason = \"A removal cannot be undone.\"",
            "reason = \"A removal is final.\"",
        )],
        &[(
            "instead = \"Move the file aside.\"",
            "instead = \"Rename it.\"",
        )],
    ] {
        calls_nothing(edits);
    }
    calls_nothing(&[
        (
            "reason = \"A removal cannot be undone.\"",
            "reason = \"A removal is final.\"",
        ),
        (
            "instead = \"Move the file aside.\"",
            "instead = \"Rename it.\"",
        ),
    ]);
}

// Mutation that fails it: a tool row's description added to the lines of the row, after the line
// of its verb, fails it, the description's line being listed.
#[test]
fn a_tool_row_s_description_changed_alone_lists_nothing() {
    calls_nothing(&[(
        "description = \"Checks.\"",
        "description = \"Checks the seat.\"",
    )]);
}
