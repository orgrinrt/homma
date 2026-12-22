//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface changes` over the `miss` of a `start_step`: a step whose word differs between two
//! commits, a step added with `report` and a step of `stop` removed are listed by the step's id and
//! its word or words; a step added with `stop` is not; and `--check` refuses a message without them.

mod support;

use std::path::Path;

use support::seats::{put, run_git, text};
use support::surface::{BLESSING, blessed, checked, over, present};

/// A step row of `id` with `fields` after its run.
fn row(id: &str, fields: &str) -> String {
    format!("[[start_step]]\nid = \"{id}\"\ndescription = \"d\"\nrun = [\"true\"]\n{fields}\n")
}

/// `rows` written as the file of steps and committed.
fn commit_steps(root: &Path, rows: &str) {
    put(root, "registry/steps.toml", rows);
    run_git(root, &["add", "registry/steps.toml"]);
    run_git(root, &["commit", "-qm", "the steps"]);
}

/// `homma surface changes HEAD~1..HEAD` over `root`, which must succeed.
fn listed(root: &Path) -> String {
    let out = over(root, &["changes", "HEAD~1..HEAD"]);
    assert!(out.status.success(), "{}", text(&out));
    text(&out)
}

/// The lines of `said` that name the step `id`.
fn lines_of<'a>(said: &'a str, id: &str) -> Vec<&'a str> {
    said.lines()
        .filter(|l| l.contains(&format!("`{id}`")))
        .collect()
}

#[test]
fn changes_lists_a_step_miss_that_differs_by_its_id_with_the_old_and_the_new_word() {
    // Mutation: a listing that reads no `miss` of a step lists nothing; one that lists a step
    // whose word is the same by absence and by `stop` lists `kept`; one that prints no old word
    // fails the words of the line.
    let d = present();
    commit_steps(
        d.path(),
        &[
            row("lets", ""),
            row("tightens", "miss = \"report\""),
            row("kept", "miss = \"stop\""),
        ]
        .concat(),
    );
    commit_steps(
        d.path(),
        &[
            row("lets", "miss = \"report\""),
            row("tightens", "miss = \"stop\""),
            row("kept", ""),
        ]
        .concat(),
    );
    let said = listed(d.path());
    let lets = lines_of(&said, "lets");
    assert_eq!(lets.len(), 1, "{said}");
    assert!(
        lets[0].contains("miss stop") && lets[0].contains("to") && lets[0].contains("miss report"),
        "{said}"
    );
    let tightens = lines_of(&said, "tightens");
    assert_eq!(tightens.len(), 1, "{said}");
    assert!(
        tightens[0].find("miss report") < tightens[0].find("miss stop"),
        "the old word first: {said}"
    );
    assert!(
        lines_of(&said, "kept").is_empty(),
        "a word the same by absence and by `stop` is no change: {said}"
    );
}

#[test]
fn changes_lists_a_step_added_with_report_and_not_one_added_with_stop() {
    // Mutation: a listing of every added step lists `quiet`; one that lists no added step lists
    // `reports` no more.
    let d = present();
    commit_steps(d.path(), &row("old", ""));
    commit_steps(
        d.path(),
        &[
            row("old", ""),
            row("reports", "miss = \"report\""),
            row("quiet", ""),
            row("firm", "miss = \"stop\""),
        ]
        .concat(),
    );
    let said = listed(d.path());
    let reports = lines_of(&said, "reports");
    assert_eq!(reports.len(), 1, "{said}");
    assert!(
        reports[0].contains("added") && reports[0].contains("miss report"),
        "{said}"
    );
    assert!(lines_of(&said, "quiet").is_empty(), "{said}");
    assert!(lines_of(&said, "firm").is_empty(), "{said}");
}

#[test]
fn changes_lists_a_step_of_stop_removed_and_not_one_of_report() {
    // Mutation: a listing that lists no removed step lists neither; one that lists a removed step
    // of `report` lists `softer`.
    let d = present();
    commit_steps(
        d.path(),
        &[
            row("held", ""),
            row("firm", "miss = \"stop\""),
            row("softer", "miss = \"report\""),
            row("stays", ""),
        ]
        .concat(),
    );
    commit_steps(d.path(), &row("stays", ""));
    let said = listed(d.path());
    for id in ["held", "firm"] {
        let lines = lines_of(&said, id);
        assert_eq!(lines.len(), 1, "{id}: {said}");
        assert!(
            lines[0].contains("taken out") && lines[0].contains("miss stop"),
            "{id}: {said}"
        );
    }
    assert!(lines_of(&said, "softer").is_empty(), "{said}");
    assert!(lines_of(&said, "stays").is_empty(), "{said}");
}

#[test]
fn changes_check_refuses_a_message_without_the_list_of_a_step_miss_and_passes_one_with_it() {
    // Mutation: a check that reads no step's `miss` passes the message without the list.
    let d = blessed();
    commit_steps(d.path(), &row("lets", ""));
    put(
        d.path(),
        "registry/steps.toml",
        &row("lets", "miss = \"report\""),
    );
    run_git(d.path(), &["add", "registry/steps.toml"]);
    let without = checked(d.path(), &format!("feat: let a step pass\n\n{BLESSING}\n"));
    assert!(!without.status.success(), "{}", text(&without));
    assert!(text(&without).contains("`lets`"), "{}", text(&without));
    // The list the verb owes, with the blessing, is the message that passes.
    let owed = over(d.path(), &["changes"]);
    assert!(owed.status.success(), "{}", text(&owed));
    let with = checked(
        d.path(),
        &format!("feat: let a step pass\n\n{}", text(&owed)),
    );
    assert!(with.status.success(), "{}", text(&with));
}
