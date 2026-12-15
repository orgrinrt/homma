//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where the rows came from: a start composes from the checked-out head only,
//! and a layer of the manifest git does not track carries no guarded table.

use std::fs;
use std::path::Path;
use std::process::Command;

use homma_core::release::git as git_reader;
use homma_org::seats::{self, Content};

use super::{CLASSES, SEATS, put};

fn git(root: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

const MANIFEST: &str = "[workspace]\nname = \"w\"\n";

/// A content repository with the rows and the manifest committed.
pub(super) fn committed() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "registry/seats.toml", SEATS);
    put(d.path(), "homma.toml", MANIFEST);
    git(d.path(), &["init", "-q"]);
    git(d.path(), &["add", "."]);
    git(d.path(), &[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@example.invalid",
        "commit",
        "-q",
        "-m",
        "rows",
    ]);
    d
}

/// The head check's lines over the repository at `root` as it stands, with
/// the layers `layers` beside the manifest and the list files `lists`.
fn refused_with(root: &Path, layers: &[&str], lists: &[&str]) -> Vec<String> {
    let mut texts = vec![(
        "homma.toml".to_string(),
        fs::read_to_string(root.join("homma.toml")).unwrap_or_default(),
    )];
    for l in layers {
        texts.push((
            (*l).to_string(),
            fs::read_to_string(root.join(l)).unwrap_or_default(),
        ));
    }
    let content = Content::new(root, texts);
    let lists: Vec<String> = lists.iter().map(|l| (*l).to_string()).collect();
    let args = seats::head_status_args(&content, &lists);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let status = git_reader::status_entries(root, &args).unwrap();
    seats::head_check(
        &content,
        &lists,
        status
            .iter()
            .map(|e| (e.xy.as_str(), e.path.as_str(), e.from.as_deref())),
        |path| git_reader::show(root, "HEAD", path),
    )
    .expect("git reads the repository")
    .iter()
    .map(|r| r.line().to_string())
    .collect()
}

pub(super) fn refused(root: &Path) -> Vec<String> {
    refused_with(root, &[], &[])
}

/// Commit everything in the repository at `root`.
fn commit_all(root: &Path) {
    git(root, &["add", "."]);
    git(root, &[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@example.invalid",
        "commit",
        "-q",
        "-m",
        "more",
    ]);
}

/// Rows of a kind that is not homma's, which change all day.
const TICKETS: &str = "[[ticket]]\nid = \"one\"\ntitle = \"A ticket.\"\n";

pub(super) fn one_naming(lines: &[String], file: &str, word: &str) {
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains(&format!("`{file}`")) && lines[0].contains(word),
        "{lines:?}"
    );
}

#[test]
fn a_clean_tree_binds() {
    let d = committed();
    assert_eq!(refused(d.path()), Vec::<String>::new());
}

#[test]
fn a_row_file_modified_in_the_working_tree_is_refused_by_name() {
    let d = committed();
    put(
        d.path(),
        "registry/seats.toml",
        &SEATS.replace("primary", "first"),
    );
    one_naming(&refused(d.path()), "registry/seats.toml", "modified");
}

#[test]
fn a_row_file_staged_is_refused_by_name() {
    let d = committed();
    put(
        d.path(),
        "registry/seats.toml",
        &SEATS.replace("primary", "first"),
    );
    git(d.path(), &["add", "registry/seats.toml"]);
    one_naming(&refused(d.path()), "registry/seats.toml", "staged");
}

#[test]
fn a_row_file_removed_is_refused_by_name() {
    let d = committed();
    fs::remove_file(d.path().join("registry/classes.toml")).unwrap();
    let lines = refused(d.path());
    assert!(
        lines
            .iter()
            .any(|l| l.contains("`registry/classes.toml`") && l.contains("removed")),
        "{lines:?}"
    );
}

#[test]
fn a_new_file_under_the_registry_that_the_head_does_not_hold_is_refused_by_name() {
    let d = committed();
    put(
        d.path(),
        "registry/more/extra.toml",
        "[[seat_class]]\nid = \"extra\"\ndescription = \"New.\"\n",
    );
    one_naming(&refused(d.path()), "registry/more/extra.toml", "new");
}

/// A kind's name the registry folds to one of homma's: a capital, a hyphen.
const FOLDED: [&str; 3] = ["Seat_Class", "seat-class", "SEAT-CLASS"];

#[test]
fn a_new_file_writing_homma_s_kind_in_a_spelling_the_registry_folds_is_refused_by_name() {
    for kind in FOLDED {
        let d = committed();
        put(
            d.path(),
            "registry/more/extra.toml",
            &format!("[[{kind}]]\nid = \"extra\"\ndescription = \"New.\"\n"),
        );
        let lines = refused(d.path());
        assert_eq!(lines.len(), 1, "{kind}: {lines:?}");
        assert!(
            lines[0].contains("`registry/more/extra.toml`"),
            "{kind}: {lines:?}"
        );
    }
}

#[test]
fn a_modified_file_writing_homma_s_kind_in_a_spelling_the_registry_folds_is_refused_by_name() {
    for kind in FOLDED {
        let d = committed();
        put(d.path(), "registry/tickets.toml", TICKETS);
        commit_all(d.path());
        put(
            d.path(),
            "registry/tickets.toml",
            &format!("{TICKETS}\n[[{kind}]]\nid = \"extra\"\ndescription = \"New.\"\n"),
        );
        let lines = refused(d.path());
        assert_eq!(lines.len(), 1, "{kind}: {lines:?}");
        assert!(
            lines[0].contains("`registry/tickets.toml`") && lines[0].contains("modified"),
            "{kind}: {lines:?}"
        );
    }
}

#[test]
fn a_tracked_layer_of_the_manifest_differing_from_the_head_is_refused_by_name() {
    let d = committed();
    put(
        d.path(),
        "homma.toml",
        &format!("{MANIFEST}\n[session]\nrole = \"coordinator\"\n"),
    );
    one_naming(&refused(d.path()), "homma.toml", "modified");
}

#[test]
fn a_kept_file_whose_rows_of_homma_s_kinds_were_deleted_is_refused_by_name() {
    let d = committed();
    put(d.path(), "registry/seats.toml", TICKETS);
    one_naming(&refused(d.path()), "registry/seats.toml", "modified");
}

#[test]
fn a_file_holding_none_of_homma_s_kinds_on_either_side_is_not_refused() {
    let d = committed();
    put(d.path(), "registry/tickets.toml", TICKETS);
    commit_all(d.path());
    put(
        d.path(),
        "registry/tickets.toml",
        &format!("{TICKETS}\n[[ticket]]\nid = \"two\"\ntitle = \"Another.\"\n"),
    );
    put(d.path(), "registry/more/new_tickets.toml", TICKETS);
    assert_eq!(refused(d.path()), Vec::<String>::new());
    // The control: the same new file holding a class is refused.
    put(
        d.path(),
        "registry/more/new_tickets.toml",
        "[[seat_class]]\nid = \"extra\"\ndescription = \"New.\"\n",
    );
    one_naming(&refused(d.path()), "registry/more/new_tickets.toml", "new");
}

#[test]
fn a_removed_file_is_refused_only_where_the_head_s_copy_held_rows_of_homma_s_kinds() {
    let d = committed();
    put(d.path(), "registry/tickets.toml", TICKETS);
    commit_all(d.path());
    fs::remove_file(d.path().join("registry/tickets.toml")).unwrap();
    assert_eq!(refused(d.path()), Vec::<String>::new());
    fs::remove_file(d.path().join("registry/seats.toml")).unwrap();
    one_naming(&refused(d.path()), "registry/seats.toml", "removed");
}

#[test]
fn an_ignored_file_under_the_registry_holding_rows_of_homma_s_kinds_is_refused_by_name() {
    let d = committed();
    put(
        d.path(),
        ".gitignore",
        "registry/private.toml\nregistry/notes.toml\n",
    );
    commit_all(d.path());
    put(d.path(), "registry/notes.toml", TICKETS);
    assert_eq!(refused(d.path()), Vec::<String>::new());
    put(
        d.path(),
        "registry/private.toml",
        "[[seat_class]]\nid = \"hidden\"\ndescription = \"Ignored.\"\n",
    );
    one_naming(&refused(d.path()), "registry/private.toml", "ignored");
}

#[test]
fn a_file_in_an_ignored_directory_under_the_registry_holding_rows_of_homma_s_kinds_is_refused() {
    let d = committed();
    put(d.path(), ".gitignore", "registry/private/\n");
    commit_all(d.path());
    put(d.path(), "registry/private/notes.toml", TICKETS);
    assert_eq!(refused(d.path()), Vec::<String>::new());
    put(
        d.path(),
        "registry/private/deep/hidden.toml",
        "[[seat_class]]\nid = \"hidden\"\ndescription = \"Ignored.\"\n",
    );
    one_naming(
        &refused(d.path()),
        "registry/private/deep/hidden.toml",
        "ignored",
    );
}

#[test]
fn a_layer_added_to_the_index_and_not_in_the_head_is_refused_by_name() {
    let d = committed();
    put(
        d.path(),
        "homma.team.toml",
        "[surface]\nlists = [\"lists/allowed.txt\"]\n",
    );
    // Untracked, it is the overlay check's, which refuses its guarded table.
    assert_eq!(
        refused_with(d.path(), &["homma.team.toml"], &[]),
        Vec::<String>::new()
    );
    git(d.path(), &["add", "homma.team.toml"]);
    one_naming(
        &refused_with(d.path(), &["homma.team.toml"], &[]),
        "homma.team.toml",
        "added",
    );
}

#[test]
fn a_list_file_differing_from_the_head_is_refused_by_name() {
    let d = committed();
    put(d.path(), "lists/allowed.txt", "one\n");
    commit_all(d.path());
    assert_eq!(
        refused_with(d.path(), &[], &["lists/allowed.txt"]),
        Vec::<String>::new()
    );
    put(d.path(), "lists/allowed.txt", "one\ntwo\n");
    one_naming(
        &refused_with(d.path(), &[], &["lists/allowed.txt"]),
        "lists/allowed.txt",
        "modified",
    );
}

#[test]
fn a_file_outside_the_registry_and_the_manifest_is_no_concern_of_the_head_check() {
    let d = committed();
    put(d.path(), "notes/draft.md", "a draft");
    put(d.path(), "README.md", "changed");
    assert_eq!(refused(d.path()), Vec::<String>::new());
}
