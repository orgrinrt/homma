//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The check's refusals of a start's rows, each with the control that passes.

use homma_api::Workspace;
use homma_org::seats::{self, ComposedSeat, Content};

use super::put;

/// A step row of `id`, with the fields written after the three it always has.
pub(super) fn step(id: &str, fields: &str) -> String {
    format!("[[start_step]]\nid = \"{id}\"\ndescription = \"d\"\nrun = [\"true\"]\n{fields}\n")
}

/// A repository row of `id`, from `remote`, with the fields written after.
pub(super) fn repo(id: &str, remote: &str, fields: &str) -> String {
    format!("[[repository]]\nid = \"{id}\"\ndescription = \"d\"\nremote = \"{remote}\"\n{fields}\n")
}

/// A class row of `id`, with the fields written after its description.
pub(super) fn class(id: &str, fields: &str) -> String {
    format!("[[seat_class]]\nid = \"{id}\"\ndescription = \"d\"\n{fields}\n")
}

/// A seat row of `id` holding `classes`.
pub(super) fn seat(id: &str, classes: &[&str]) -> String {
    let list: Vec<String> = classes.iter().map(|c| format!("\"{c}\"")).collect();
    format!(
        "[[seat]]\nid = \"{id}\"\ndescription = \"d\"\nclasses = [{}]\n",
        list.join(", ")
    )
}

fn words(items: Option<&[&str]>) -> Option<Vec<String>> {
    items.map(|i| i.iter().map(|s| (*s).to_string()).collect())
}

/// The check over `rows`, with `[start] sources` as `sources` says: unset, or the words it lists.
pub(super) fn checked(
    rows: &str,
    sources: Option<&[&str]>,
) -> Result<Vec<ComposedSeat>, Vec<String>> {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/rows.toml", rows);
    let lines = |refused: Vec<seats::Refusal>| -> Vec<String> {
        refused.iter().map(|r| r.line().to_string()).collect()
    };
    let content = Content::new(d.path(), Vec::new()).sources(words(sources));
    let loaded = seats::load(&content).map_err(lines)?;
    let ws =
        Workspace::parse("content_repo = \"git@example.invalid:someone/content.git\"\n").unwrap();
    seats::check(&loaded, &ws, &[]).map_err(lines)
}

/// The one line `rows` is refused with, which names every word of `words`.
fn one_line(rows: &str, sources: Option<&[&str]>, words: &[&str]) {
    let refused = checked(rows, sources).expect_err("refused");
    assert_eq!(refused.len(), 1, "one line: {refused:?}");
    for w in words {
        assert!(refused[0].contains(w), "`{w}` in {refused:?}");
    }
}

#[test]
fn a_when_word_the_sources_do_not_list_is_refused() {
    let rows = |when: &str| {
        [
            step("greet", &format!("when = [\"{when}\"]")),
            class("c", "steps = [\"greet\"]"),
            seat("s", &["c"]),
        ]
        .concat()
    };
    one_line(&rows("resume"), Some(&["startup"]), &["greet", "resume"]);
    // The control: the same step at a listed word passes.
    assert!(checked(&rows("startup"), Some(&["startup"])).is_ok());
}

#[test]
fn any_when_word_is_refused_where_sources_is_unset() {
    let with = [
        step("greet", "when = [\"startup\"]"),
        class("c", "steps = [\"greet\"]"),
        seat("s", &["c"]),
    ]
    .concat();
    one_line(&with, None, &["greet", "startup"]);
    // The control: a step with no `when` passes with the key unset, and a listed word passes set.
    let without =
        [step("greet", ""), class("c", "steps = [\"greet\"]"), seat("s", &["c"])].concat();
    assert!(checked(&without, None).is_ok());
    assert!(checked(&with, Some(&["startup"])).is_ok());
}

#[test]
fn a_cycle_of_after_is_refused_naming_its_steps() {
    let rows = |c_after: &str| {
        [
            step("a", "after = [\"b\"]"),
            step("b", "after = [\"c\"]"),
            step("c", c_after),
            step("d", ""),
            class("k", "steps = [\"a\", \"b\", \"c\", \"d\"]"),
            seat("s", &["k"]),
        ]
        .concat()
    };
    let refused = checked(&rows("after = [\"a\"]"), None).unwrap_err();
    assert_eq!(refused.len(), 1, "{refused:?}");
    for named in ["`a`", "`b`", "`c`"] {
        assert!(refused[0].contains(named), "{named} in {refused:?}");
    }
    assert!(!refused[0].contains("`d`"), "{refused:?}");
    // The control: the same steps with the edge back to `a` taken out pass.
    assert!(checked(&rows(""), None).is_ok());
}

#[test]
fn a_step_after_itself_is_a_cycle_of_one() {
    let rows =
        [step("a", "after = [\"a\"]"), class("k", "steps = [\"a\"]"), seat("s", &["k"])].concat();
    one_line(&rows, None, &["`a`"]);
}

#[test]
fn an_after_the_seat_does_not_run_is_refused_naming_both() {
    let rows = |held: &str| {
        [
            step("x", "after = [\"y\"]"),
            step("y", ""),
            class("one", "steps = [\"x\"]"),
            class("two", "steps = [\"y\"]"),
            seat("alone", &["one"]),
            seat("both", &[held, "two"]),
        ]
        .concat()
    };
    // `alone` runs `x` and not `y`; `both` runs both.
    one_line(&rows("one"), None, &["alone", "`x`", "`y`"]);
    let refused = checked(&rows("one"), None).unwrap_err();
    assert!(!refused[0].contains("both"), "{refused:?}");
    // The control: a seat holding both classes passes.
    let ok = [
        step("x", "after = [\"y\"]"),
        step("y", ""),
        class("one", "steps = [\"x\"]"),
        class("two", "steps = [\"y\"]"),
        seat("both", &["one", "two"]),
    ]
    .concat();
    assert!(checked(&ok, None).is_ok());
}

#[test]
fn a_step_repository_the_seat_neither_reads_nor_pushes_to_is_refused() {
    let rows = |class_fields: &str| {
        [
            repo("notes", "git@example.invalid:glade/notes.git", ""),
            step("pull", "repositories = [\"notes\"]"),
            class("c", &format!("steps = [\"pull\"]\n{class_fields}")),
            seat("s", &["c"]),
        ]
        .concat()
    };
    one_line(&rows(""), None, &["`s`", "`pull`", "`notes`"]);
    assert!(checked(&rows("reads = [\"notes\"]"), None).is_ok());
    assert!(checked(&rows("pushes = [\"notes\"]"), None).is_ok());
}

#[test]
fn a_step_within_a_repository_the_seat_neither_reads_nor_pushes_to_is_refused() {
    // Mutation: a check that reads `repositories` alone passes the seat with no `reads`, and a
    // `within` that is read and not checked leaves the refusal out.
    let rows = |class_fields: &str| {
        [
            repo("notes", "git@example.invalid:glade/notes.git", ""),
            step("build", "within = \"notes\""),
            class("c", &format!("steps = [\"build\"]\n{class_fields}")),
            seat("s", &["c"]),
        ]
        .concat()
    };
    one_line(&rows(""), None, &["`s`", "`build`", "`notes`"]);
    assert!(checked(&rows("reads = [\"notes\"]"), None).is_ok());
    assert!(checked(&rows("pushes = [\"notes\"]"), None).is_ok());
    // A step that names the repository twice, in `repositories` and in `within`, is refused once.
    let twice = [
        repo("notes", "git@example.invalid:glade/notes.git", ""),
        step("build", "within = \"notes\"\nrepositories = [\"notes\"]"),
        class("c", "steps = [\"build\"]"),
        seat("s", &["c"]),
    ]
    .concat();
    one_line(&twice, None, &["`s`", "`build`", "`notes`"]);
}

#[test]
fn a_limit_that_is_no_whole_number_above_zero_is_refused() {
    // Mutation: a `limit` read and not checked passes zero and a negative number, and one that
    // reads a text or a fraction as none passes them too.
    let rows = |limit: &str| {
        [
            step("build", &format!("limit = {limit}")),
            class("c", "steps = [\"build\"]"),
            seat("s", &["c"]),
        ]
        .concat()
    };
    for bad in ["0", "-3", "\"ten\"", "1.5"] {
        let refused = checked(&rows(bad), None).expect_err(bad);
        assert!(
            refused
                .iter()
                .any(|l| l.contains("build") && l.contains("`limit`")),
            "{bad}: {refused:?}"
        );
    }
    // The control: a whole number above zero passes.
    assert!(checked(&rows("1"), None).is_ok());
    assert!(checked(&rows("3600"), None).is_ok());
}

#[test]
fn a_seat_whose_plan_lacks_a_step_marked_every_seat_is_refused_naming_the_seat_and_the_step() {
    // Mutation: a check that reads the flag and does not hold the seat to it passes the seat that
    // runs nothing; one that holds only the seats and not a role's classes passes the role.
    let rows = |classes: &[&str]| {
        [
            step("trust", "every_seat = true"),
            class("gives", "steps = [\"trust\"]"),
            class("plain", ""),
            seat("s", classes),
        ]
        .concat()
    };
    one_line(&rows(&["plain"]), None, &["`s`", "`trust`"]);
    assert!(checked(&rows(&["gives"]), None).is_ok());
    // Held by another class of the seat it passes, as a step's repository does.
    assert!(checked(&rows(&["plain", "gives"]), None).is_ok());
    // A role naming classes is checked as the seat it forms.
    let role = |classes: &str| {
        format!(
            "{}[[role]]\nid = \"wide\"\ndescription = \"d\"\nclasses = {classes}\n",
            rows(&["gives"])
        )
    };
    one_line(&role("[\"plain\"]"), None, &["`wide`", "`trust`"]);
    assert!(checked(&role("[\"gives\"]"), None).is_ok());
}

#[test]
fn with_no_step_marked_every_seat_nothing_is_required() {
    // Mutation: a check that requires a step of every seat where none is marked refuses the seat.
    let rows = [step("a", ""), class("plain", ""), seat("s", &["plain"])].concat();
    assert!(checked(&rows, None).is_ok());
}

#[test]
fn a_step_with_neither_run_nor_check_is_refused_naming_the_step() {
    // Mutation: a check that reads `run` alone refuses the check row, one that reads neither
    // passes the step with nothing to do, and a refusal that names no step fails the words.
    let rows = |fields: &str| {
        [
            format!("[[start_step]]\nid = \"idle\"\ndescription = \"d\"\n{fields}\n"),
            class("c", "steps = [\"idle\"]"),
            seat("s", &["c"]),
        ]
        .concat()
    };
    one_line(&rows(""), None, &["`idle`", "`run`", "`check`"]);
    // The controls: a step with a run, a check row, and a step with both pass.
    assert!(checked(&rows("run = [\"true\"]"), None).is_ok());
    assert!(checked(&rows("check = [\"true\"]"), None).is_ok());
    assert!(checked(&rows("run = [\"true\"]\ncheck = [\"true\"]"), None).is_ok());
}

#[test]
fn a_step_repository_another_class_of_the_seat_reads_passes() {
    let rows = [
        repo("notes", "git@example.invalid:glade/notes.git", ""),
        step("pull", "repositories = [\"notes\"]"),
        class("runs", "steps = [\"pull\"]"),
        class("reads", "reads = [\"notes\"]"),
        seat("s", &["runs", "reads"]),
    ]
    .concat();
    assert!(checked(&rows, None).is_ok());
}

#[test]
fn two_repositories_of_one_directory_are_refused() {
    let written = [
        repo(
            "a",
            "git@example.invalid:glade/one.git",
            "directory = \"shared\"",
        ),
        repo(
            "b",
            "git@example.invalid:glade/two.git",
            "directory = \"shared\"",
        ),
    ]
    .concat();
    one_line(&written, None, &["`a`", "`b`"]);
    // One's default directory is the other's written one.
    let defaulted = [
        repo("a", "git@example.invalid:glade/one.git", ""),
        repo(
            "b",
            "git@example.invalid:glade/two.git",
            "directory = \"one\"",
        ),
    ]
    .concat();
    one_line(&defaulted, None, &["`a`", "`b`"]);
    // The control: two directories pass.
    let apart = [
        repo("a", "git@example.invalid:glade/one.git", ""),
        repo("b", "git@example.invalid:glade/two.git", ""),
    ]
    .concat();
    assert!(checked(&apart, None).is_ok());
}

#[test]
fn a_directory_that_is_no_plain_name_is_refused() {
    for dir in ["a/b", "/abs", ".", "..", "", "x\\\\y", "a/", "../up"] {
        let rows = repo(
            "r",
            "git@example.invalid:glade/r.git",
            &format!("directory = \"{dir}\""),
        );
        one_line(&rows, None, &["`r`"]);
    }
    // The control: a plain name, a dot inside it and a dash among them pass.
    for dir in ["notes", "my.notes", "my-notes", ".hidden"] {
        let rows = repo(
            "r",
            "git@example.invalid:glade/r.git",
            &format!("directory = \"{dir}\""),
        );
        assert!(checked(&rows, None).is_ok(), "{dir}");
    }
}

#[test]
fn a_remote_with_no_last_segment_and_no_directory_is_refused_as_no_plain_name() {
    for remote in ["git@example.invalid:", "/", ".git"] {
        one_line(&repo("r", remote, ""), None, &["`r`"]);
    }
}

#[test]
fn every_start_reference_no_row_answers_is_refused_by_name() {
    let base = |c: &str, s: &str, extra: &str| {
        [
            repo("real", "git@example.invalid:glade/real.git", ""),
            step("one", s),
            class("k", &format!("steps = [\"one\"]\n{c}")),
            seat("s", &["k"]),
            extra.to_string(),
        ]
        .concat()
    };
    // The control: every field names a row there is.
    let ok = [
        repo("real", "git@example.invalid:glade/real.git", ""),
        step("one", "repositories = [\"real\"]"),
        class(
            "k",
            "steps = [\"one\"]\nreads = [\"real\"]\npushes = [\"real\"]",
        ),
        seat("s", &["k"]),
    ]
    .concat();
    assert!(checked(&ok, None).is_ok());
    // Each field naming a row no row answers.
    let cases = [
        (
            "seat_class",
            "steps",
            base("", "", "").replace("steps = [\"one\"]", "steps = [\"ghost\"]"),
        ),
        ("seat_class", "reads", base("reads = [\"ghost\"]", "", "")),
        ("seat_class", "pushes", base("pushes = [\"ghost\"]", "", "")),
        ("start_step", "after", base("", "after = [\"ghost\"]", "")),
        (
            "start_step",
            "repositories",
            base("", "repositories = [\"ghost\"]", ""),
        ),
    ];
    for (kind, field, rows) in cases {
        let refused = checked(&rows, None).unwrap_err();
        assert!(
            refused
                .iter()
                .any(|l| l.contains(kind) && l.contains(&format!("`{field}`"))),
            "{kind}.{field}: {refused:?}"
        );
    }
}
