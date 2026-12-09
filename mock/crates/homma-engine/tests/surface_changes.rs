//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface changes` over the rows: every row whose value, places or
//! miss rule differs between two commits, by its key and what changed, the old
//! and new value where they are not text, `text changed` where they are, and
//! nothing of a secret but its name; `--check` refusing a message that does not
//! carry that list and end on the blessing's words, and every such commit where
//! no blessing is configured; and in a commit hook, the change of the commit
//! being made, read from the index the commit is made from.

mod support;

use std::path::Path;

use support::git;
use support::seats::{put, run_git, text};
use support::surface::{BLESSING, blessed, checked, edit, over, present};

/// `file` under `root` with `from` replaced by `to`, committed.
fn commit_edit(root: &Path, file: &str, from: &str, to: &str) {
    edit(root, file, from, to);
    run_git(root, &["commit", "-qam", "an edit"]);
}

/// `homma surface changes HEAD~1..HEAD` over `root`, which must succeed.
fn listed(root: &Path) -> String {
    let out = over(root, &["changes", "HEAD~1..HEAD"]);
    assert!(out.status.success(), "{}", text(&out));
    text(&out)
}

/// The lines of `said` that hold `words`.
fn lines_with<'a>(said: &'a str, words: &str) -> Vec<&'a str> {
    said.lines().filter(|l| l.contains(words)).collect()
}

#[test]
fn a_number_and_a_flag_that_changed_are_listed_by_key_with_the_old_and_new_value() {
    let d = present();
    edit(
        d.path(),
        "registry/tables.toml",
        "number = 30",
        "number = 45",
    );
    commit_edit(
        d.path(),
        "registry/tables.toml",
        "flag = false",
        "flag = true",
    );
    let said = listed(d.path());
    assert_eq!(
        lines_with(&said, "tidyAfterDays"),
        ["tidyAfterDays value 30 to 45"],
        "{said}"
    );
    assert_eq!(
        lines_with(&said, "signCommits"),
        ["signCommits value false to true"],
        "{said}"
    );
    assert_eq!(said.lines().count(), 2, "{said}");
}

#[test]
fn a_text_that_changed_is_listed_as_text_changed_and_neither_text_is_printed() {
    let d = present();
    commit_edit(
        d.path(),
        "registry/tables.toml",
        "\"fixture-model\"",
        "\"later-model\"",
    );
    let said = listed(d.path());
    assert_eq!(
        lines_with(&said, "fixtureModel"),
        ["fixtureModel value text changed"],
        "{said}"
    );
    assert!(
        !said.contains("fixture-model") && !said.contains("later-model"),
        "{said}"
    );
}

#[test]
fn a_value_that_turned_from_a_number_to_a_text_is_text_changed() {
    let d = present();
    commit_edit(
        d.path(),
        "registry/tables.toml",
        "number = 30",
        "text = \"monthly\"",
    );
    let said = listed(d.path());
    assert_eq!(
        lines_with(&said, "tidyAfterDays"),
        ["tidyAfterDays value text changed"],
        "{said}"
    );
    assert!(!said.contains("monthly"), "{said}");
}

#[test]
fn a_changed_list_of_items_is_listed_without_an_item() {
    let d = present();
    commit_edit(
        d.path(),
        "registry/values.toml",
        "items = [\"read\", \"edit\"]",
        "items = [\"read\", \"write\"]",
    );
    let said = listed(d.path());
    assert_eq!(
        lines_with(&said, "shownTools"),
        ["shownTools building_tools value items changed"],
        "{said}"
    );
    assert!(!said.contains("write") && !said.contains("edit"), "{said}");
}

#[test]
fn a_value_a_class_gives_is_listed_by_its_key_and_its_row() {
    let d = present();
    commit_edit(
        d.path(),
        "registry/values.toml",
        "number = 60",
        "number = 80",
    );
    let said = listed(d.path());
    assert_eq!(
        said.trim(),
        "FIXTURE_TURNS building_turns value 60 to 80",
        "{said}"
    );
}

#[test]
fn a_changed_miss_rule_is_listed_old_and_new() {
    let d = present();
    commit_edit(
        d.path(),
        "registry/overlay.toml",
        "miss = \"report\"",
        "miss = \"stop\"",
    );
    let said = listed(d.path());
    assert_eq!(
        lines_with(&said, "FIXTURE_REGION"),
        ["FIXTURE_REGION miss rule miss report to miss stop env_dialog"],
        "{said}"
    );
}

#[test]
fn a_secret_is_listed_by_its_name_alone() {
    let d = present();
    commit_edit(
        d.path(),
        "registry/overlay.toml",
        "miss = \"stop\"",
        "miss = \"report\"",
    );
    let said = listed(d.path());
    assert_eq!(
        lines_with(&said, "FIXTURE_TOKEN"),
        ["FIXTURE_TOKEN miss rule miss stop env_dialog to miss report"],
        "{said}"
    );
}

#[test]
fn changed_places_are_listed_old_and_new() {
    let d = present();
    commit_edit(
        d.path(),
        "registry/overlay.toml",
        "text = \"north\"\nby_hand = [\"env_dialog\"]",
        "text = \"north\"\nby_hand = [\"setup_env\"]",
    );
    let said = listed(d.path());
    let region = lines_with(&said, "FIXTURE_REGION places");
    assert_eq!(region.len(), 1, "{said}");
    assert!(
        region[0].contains("env_dialog") && region[0].contains("setup_env"),
        "{said}"
    );
    assert!(!said.contains("north"), "{said}");
}

#[test]
fn a_row_added_and_a_row_taken_out_are_listed() {
    let d = present();
    let tables = d.path().join("registry/tables.toml");
    let was = std::fs::read_to_string(&tables).unwrap();
    let cut = was.find("[[surface_key]]\nid = \"stale_note\"").unwrap();
    std::fs::write(
        &tables,
        format!(
            "{}[[surface_key]]\nid = \"later\"\nkey = [\"laterKey\"]\nform = \"setting\"\nnumber = \
             7\n",
            &was[.. cut]
        ),
    )
    .unwrap();
    run_git(d.path(), &["commit", "-qam", "a row in, a row out"]);
    let said = listed(d.path());
    assert_eq!(
        lines_with(&said, "laterKey"),
        ["laterKey added 7"],
        "{said}"
    );
    assert_eq!(
        lines_with(&said, "staleNote"),
        ["staleNote taken out"],
        "{said}"
    );
}

/// The fixture with a commit adding a step that runs at `resume`, and `[start] sources` as `sources`.
fn step_committed(sources: &str) -> tempfile::TempDir {
    let d = present();
    put(
        d.path(),
        "registry/greet.toml",
        "[[start_step]]\nid = \"greet\"\ndescription = \"Greets.\"\nrun = [\"true\"]\nwhen = \
         [\"resume\"]\n",
    );
    let manifest = std::fs::read_to_string(d.path().join("homma.toml")).unwrap();
    put(
        d.path(),
        "homma.toml",
        &format!("{manifest}\n[start]\nsources = [{sources}]\n"),
    );
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-qm", "a step"]);
    d
}

#[test]
fn a_step_at_a_source_the_manifest_lists_is_no_refusal_of_the_commit_adding_it() {
    let d = step_committed("\"startup\", \"resume\"");
    let out = over(d.path(), &["changes", "HEAD~1..HEAD"]);
    assert!(out.status.success(), "{}", text(&out));
}

#[test]
fn a_step_at_a_source_the_manifest_does_not_list_is_refused_where_it_is_added() {
    let d = step_committed("\"startup\"");
    let out = over(d.path(), &["changes", "HEAD~1..HEAD"]);
    assert!(!out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("`greet`") && text(&out).contains("resume"),
        "{}",
        text(&out)
    );
}

#[test]
fn two_commits_with_the_same_rows_list_nothing() {
    let d = present();
    put(d.path(), "notes.txt", "a note\n");
    run_git(d.path(), &["add", "notes.txt"]);
    run_git(d.path(), &["commit", "-qm", "a note"]);
    assert_eq!(listed(d.path()).trim(), "");
}

/// The fixture blessed, a number changed and staged.
fn staged_change() -> tempfile::TempDir {
    let d = blessed();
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
fn a_message_carrying_the_list_and_ending_on_the_blessing_passes() {
    let d = staged_change();
    let out = checked(
        d.path(),
        &format!("feat: tidy later\n\ntidyAfterDays value 30 to 45\n\n{BLESSING}\n"),
    );
    assert!(out.status.success(), "{}", text(&out));
}

#[test]
fn a_message_lacking_the_list_is_refused_with_the_list_it_owes() {
    let d = staged_change();
    let out = checked(d.path(), &format!("feat: tidy later\n\n{BLESSING}\n"));
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("tidyAfterDays value 30 to 45"),
        "{}",
        text(&out)
    );
}

#[test]
fn a_message_not_ending_on_the_blessing_is_refused() {
    let d = staged_change();
    let out = checked(
        d.path(),
        &format!("feat: tidy later\n\n{BLESSING}\n\ntidyAfterDays value 30 to 45\n"),
    );
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let said = text(&out);
    let owed: Vec<&str> = said.lines().collect();
    assert_eq!(
        owed.last(),
        Some(&BLESSING),
        "the list it owes ends on the words: {said}"
    );
    assert!(owed.contains(&"tidyAfterDays value 30 to 45"), "{said}");
}

#[test]
fn with_no_blessing_configured_a_commit_changing_a_row_is_refused_naming_the_key_to_set() {
    let d = present();
    edit(
        d.path(),
        "registry/tables.toml",
        "number = 30",
        "number = 45",
    );
    run_git(d.path(), &["add", "registry/tables.toml"]);
    let out = checked(
        d.path(),
        "feat: tidy later\n\ntidyAfterDays value 30 to 45\n\nblessed\n",
    );
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("set [surface] blessing"),
        "{}",
        text(&out)
    );
}

#[test]
fn a_commit_changing_no_row_passes_whatever_its_message_and_with_no_blessing() {
    let d = present();
    put(d.path(), "notes.txt", "a note\n");
    run_git(d.path(), &["add", "notes.txt"]);
    let out = checked(d.path(), "docs: a note\n");
    assert!(out.status.success(), "{}", text(&out));
}

/// A commit-msg hook in `root` running `changes --check` on the message.
fn hooked(root: &Path) {
    let bin = assert_cmd::cargo::cargo_bin("homma-engine");
    let hook = root.join(".git/hooks/commit-msg");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::write(
        &hook,
        format!(
            "#!/bin/sh\nexec \"{}\" --config \"{}\" surface changes --check \"$1\"\n",
            bin.display(),
            root.join("homma.toml").display()
        ),
    )
    .unwrap();
    let mut mode = std::fs::metadata(&hook).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o755);
    std::fs::set_permissions(&hook, mode).unwrap();
}

/// `git commit <args>` in `root` with `message`, as a person runs it.
fn commit(root: &Path, args: &[&str], message: &str) -> std::process::Output {
    git()
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .current_dir(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .arg("commit")
        .args(args)
        .args(["-m", message])
        .output()
        .unwrap()
}

#[test]
fn in_a_commit_hook_of_commit_a_the_change_is_read_from_the_index_the_commit_is_made_from() {
    let d = blessed();
    hooked(d.path());
    edit(
        d.path(),
        "registry/tables.toml",
        "number = 30",
        "number = 45",
    );
    let refused = commit(
        d.path(),
        &["-q", "-a"],
        &format!("feat: tidy later\n\n{BLESSING}"),
    );
    assert!(!refused.status.success(), "{}", text(&refused));
    assert!(
        text(&refused).contains("tidyAfterDays value 30 to 45"),
        "{}",
        text(&refused)
    );
    let made = commit(
        d.path(),
        &["-q", "-a"],
        &format!("feat: tidy later\n\ntidyAfterDays value 30 to 45\n\n{BLESSING}"),
    );
    assert!(made.status.success(), "{}", text(&made));
}

#[test]
fn in_a_commit_hook_of_a_commit_of_paths_the_change_is_read_from_the_index_the_commit_is_made_from()
{
    let d = blessed();
    hooked(d.path());
    edit(
        d.path(),
        "registry/tables.toml",
        "flag = false",
        "flag = true",
    );
    let refused = commit(
        d.path(),
        &["-q", "registry/tables.toml"],
        &format!("feat: sign\n\n{BLESSING}"),
    );
    assert!(!refused.status.success(), "{}", text(&refused));
    assert!(
        text(&refused).contains("signCommits value false to true"),
        "{}",
        text(&refused)
    );
}
