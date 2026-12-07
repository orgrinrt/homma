//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface changes`, each side read from its own commit alone: its
//! manifest and the layers git tracks at it, its `[surface] lists` and list
//! files, its guard and its hook rows, a layer git does not track in neither;
//! `--check` reading git's comment character and a blessing of several lines;
//! and the head, where only an unborn one is a first commit.

mod support;

use std::path::Path;

use support::seats::{put, run_git, text};
use support::surface::{BLESSING, blessed, checked, edit, over};

/// `homma surface changes <args>` over `root`, which must succeed.
fn listed(root: &Path, args: &[&str]) -> String {
    let out = over(
        root,
        &["changes"]
            .into_iter()
            .chain(args.iter().copied())
            .collect::<Vec<_>>(),
    );
    assert!(out.status.success(), "{}", text(&out));
    text(&out)
}

/// The fixture blessed, its list `base` moved to another file in the same
/// change of the manifest, staged.
fn list_renamed() -> tempfile::TempDir {
    let d = blessed();
    run_git(d.path(), &["mv", "lists/base.json", "lists/core.json"]);
    edit(
        d.path(),
        "homma.toml",
        "base = \"lists/base.json\"",
        "base = \"lists/core.json\"",
    );
    run_git(d.path(), &["add", "homma.toml"]);
    d
}

#[test]
fn a_list_moved_to_another_file_by_its_commit_lists_nothing_under_each_side_s_own_lists() {
    let d = list_renamed();
    assert_eq!(listed(d.path(), &[]).trim(), "");
    run_git(d.path(), &["commit", "-qm", "the list moved"]);
    assert_eq!(listed(d.path(), &["HEAD~1..HEAD"]).trim(), "");
}

/// The fixture blessed, a guard entry added with a list key under it, and the
/// lines that key's item gives the seat.
fn guarded_added() -> tempfile::TempDir {
    let d = blessed();
    edit(
        d.path(),
        "homma.toml",
        "[surface]\n",
        "[surface]\nguarded = [[\"fixtureGuarded\"]]\n",
    );
    edit(
        d.path(),
        "lists/building.json",
        "\"enabledPlugins\"",
        "\"fixtureGuarded\": [\"kept\"],\n  \"enabledPlugins\"",
    );
    run_git(d.path(), &["commit", "-qam", "a guard entry and its key"]);
    d
}

#[test]
fn a_commit_adding_a_guard_entry_is_read_under_its_own_guard_whatever_the_working_tree_holds() {
    let d = guarded_added();
    // The working tree takes the entry out again; the commit is read under
    // the guard it holds.
    edit(
        d.path(),
        "homma.toml",
        "guarded = [[\"fixtureGuarded\"]]\n",
        "",
    );
    let said = listed(d.path(), &["HEAD~1..HEAD"]);
    let got: Vec<&str> = said.lines().collect();
    assert_eq!(
        got,
        ["builder_seat added fixtureGuarded allow kept", BLESSING],
        "{said}"
    );
}

#[test]
fn a_commit_taking_out_a_guard_entry_reads_the_earlier_side_under_the_entry_it_held() {
    let d = guarded_added();
    edit(
        d.path(),
        "homma.toml",
        "guarded = [[\"fixtureGuarded\"]]\n",
        "",
    );
    edit(
        d.path(),
        "lists/building.json",
        "\"fixtureGuarded\": [\"kept\"],\n  ",
        "",
    );
    run_git(d.path(), &["add", "homma.toml", "lists/building.json"]);
    let said = listed(d.path(), &[]);
    let got: Vec<&str> = said.lines().collect();
    assert_eq!(
        got,
        ["builder_seat taken out fixtureGuarded allow kept", BLESSING],
        "{said}"
    );
}

#[test]
fn a_layer_git_does_not_track_is_in_neither_side() {
    let d = blessed();
    put(
        d.path(),
        "homma.local.toml",
        "[[agent.hooks.Stop]]\nplace = \"user\"\nrun = \"scripts/late\"\n\n[surface]\nguarded = \
         [[\"tidyAfterDays\"]]\n",
    );
    edit(
        d.path(),
        "registry/tables.toml",
        "number = 30",
        "number = 45",
    );
    run_git(d.path(), &["add", "registry/tables.toml"]);
    let said = listed(d.path(), &[]);
    let got: Vec<&str> = said.lines().collect();
    assert_eq!(got, ["tidyAfterDays value 30 to 45", BLESSING], "{said}");
    run_git(d.path(), &["commit", "-qm", "a number"]);
    let said = listed(d.path(), &["HEAD~1..HEAD"]);
    let got: Vec<&str> = said.lines().collect();
    assert_eq!(got, ["tidyAfterDays value 30 to 45", BLESSING], "{said}");
}

/// The fixture with a blessing of two lines committed and a number changed
/// and staged.
fn two_line_blessing() -> tempfile::TempDir {
    let d = blessed();
    edit(
        d.path(),
        "homma.toml",
        &format!("blessing = \"{BLESSING}\""),
        "blessing = \"blessed as listed\\nby the one who read it\"",
    );
    run_git(d.path(), &["commit", "-qam", "a blessing of two lines"]);
    edit(
        d.path(),
        "registry/tables.toml",
        "number = 30",
        "number = 45",
    );
    run_git(d.path(), &["add", "registry/tables.toml"]);
    d
}

#[test]
fn a_blessing_of_two_lines_is_listed_last_and_a_message_ending_on_both_in_order_passes() {
    let d = two_line_blessing();
    let said = listed(d.path(), &[]);
    let got: Vec<&str> = said.lines().collect();
    assert_eq!(
        got,
        ["tidyAfterDays value 30 to 45", "blessed as listed", "by the one who read it"],
        "{said}"
    );
    let out = checked(
        d.path(),
        "feat: later\n\ntidyAfterDays value 30 to 45\n\nblessed as listed\nby the one who read \
         it\n",
    );
    assert!(out.status.success(), "{}", text(&out));
    let out = checked(
        d.path(),
        "feat: later\n\ntidyAfterDays value 30 to 45\n\nby the one who read it\nblessed as \
         listed\n",
    );
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
}

#[test]
fn the_comment_lines_after_the_words_are_left_out_under_git_s_comment_character() {
    let d = two_line_blessing();
    run_git(d.path(), &["config", "core.commentChar", ";"]);
    let words = "tidyAfterDays value 30 to 45\n\nblessed as listed\nby the one who read it\n";
    let out = checked(
        d.path(),
        &format!("feat: later\n\n{words}; a comment of git's\n;\n"),
    );
    assert!(out.status.success(), "{}", text(&out));
    let out = checked(
        d.path(),
        &format!("feat: later\n\n{words}# no comment under this character\n"),
    );
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
}

#[test]
fn a_head_that_does_not_resolve_and_is_not_unborn_is_refused_naming_it() {
    let d = blessed();
    put(
        d.path(),
        ".git/HEAD",
        "0123456789abcdef0123456789abcdef01234567\n",
    );
    let out = over(d.path(), &["changes"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("`HEAD` does not resolve"),
        "{}",
        text(&out)
    );
    assert!(!text(&out).contains("added"), "{}", text(&out));
}

#[test]
fn an_unborn_head_is_a_first_commit_and_lists_every_row_it_adds() {
    let d = blessed();
    run_git(d.path(), &["checkout", "-q", "--orphan", "later"]);
    let said = listed(d.path(), &[]);
    assert!(
        said.lines().any(|l| l == "fixtureModel added text"),
        "{said}"
    );
    assert_eq!(said.lines().last(), Some(BLESSING), "{said}");
}
