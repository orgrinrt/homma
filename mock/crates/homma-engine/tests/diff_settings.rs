//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma diff` gives one answer for one change, whatever the person set for a diff and whatever the
//! environment says.

#![cfg(unix)]

mod support;

use std::path::Path;

use homma_core::testing::set_hooks_path;
use support::changes::{Repo, diff_in, lines};
use support::remote::write;
use support::{bin, git_in};

/// Run git's `config` for `key` at `root`.
fn configured(root: &Path, key: &str, value: &str) {
    git_in(root, &["config", key, value]);
}

/// `file` committed as `text` in the repository at `root`.
fn committed_in(root: &Path, text: &str) {
    write(root, "file", text);
    for (key, value) in [("user.email", "t@t"), ("user.name", "t"), ("commit.gpgsign", "false")] {
        configured(root, key, value);
    }
    set_hooks_path(root, ".git/hooks");
    git_in(root, &["add", "file"]);
    git_in(root, &["commit", "-q", "-m", "feat: a file"]);
}

/// A file whose last block an insertion may be said to begin at two places of.
const BLOCKS: &str = "/**\n * a\n */\na\n\n/**\n * c\n */\nc\n";

/// A change with something in it for every setting below to reach.
fn changed() -> Repo {
    let repo = Repo::new(8000);
    let inner = repo.root.join("inner");
    git_in(&repo.root, &["init", "-q", "inner"]);
    committed_in(&inner, "one\n");
    let first = lines("of a file that moves", 30);
    let second = lines("of another one that moves", 30);
    let stays = lines("of a file that stays put", 30);
    repo.commit(&[
        ("first", &first),
        ("second", &second),
        ("stays", &stays),
        ("sub/a", "one\n"),
        ("text.shown", "one\n"),
        (".gitattributes", "*.shown diff=shown\n"),
        ("\u{e4}", "one\n"),
        ("swapped", "once\n\n\n\n\n"),
        ("blocks", BLOCKS),
    ]);
    // two moved with an edit, which is over a limit of one
    for (from, to, text) in [("first", "moved", &first), ("second", "moved too", &second)] {
        repo.git(&["mv", from, to]);
        repo.write(to, &text.replacen("1 of", "one of", 1));
    }
    repo.write(
        "stays",
        &stays
            .replacen("4 of", "four of", 1)
            .replacen("15 of", "fifteen of", 1),
    );
    repo.write("sub/a", "two\n");
    repo.write("text.shown", "two\n");
    repo.write("\u{e4}", "two\n");
    // the one line there is once stays under one algorithm, and the empty ones under another
    repo.write("swapped", "\n\n\n\nonce\n");
    repo.write(
        "blocks",
        &BLOCKS.replacen("/**\n * c", "/**\n * b\n */\nb\n\n/**\n * c", 1),
    );
    committed_in(&inner, "two\n");
    write(&inner, "file", "three\n");
    repo
}

// Mutation that fails it: any flag that fixes one of these left out of the call.
#[test]
fn what_the_person_set_for_a_diff_changes_nothing_of_the_answer() {
    let repo = changed();
    let plain = repo.printed(&[]);
    assert!(plain.contains("rename from first\n"), "{plain}");

    let mut reached = Vec::new();
    for (key, value) in [
        ("diff.noprefix", "true"),
        ("diff.mnemonicPrefix", "true"),
        ("diff.external", "no-such-differ-anywhere"),
        ("diff.shown.command", "no-such-differ-anywhere"),
        ("diff.shown.textconv", "rev"),
        ("color.diff", "always"),
        ("diff.renames", "false"),
        ("diff.renameLimit", "1"),
        ("diff.context", "0"),
        ("diff.interHunkContext", "20"),
        ("diff.relative", "true"),
        ("diff.algorithm", "patience"),
        ("diff.indentHeuristic", "false"),
        ("diff.submodule", "log"),
        ("diff.ignoreSubmodules", "all"),
        ("core.abbrev", "40"),
        ("core.quotePath", "false"),
    ] {
        configured(&repo.root, key, value);
        if repo.diff(&[]).1 != plain || diff_in(&repo.root.join("sub"), &[".."]).1 != plain {
            reached.push(key);
        }
        repo.git(&["config", "--unset", key]);
    }
    for (key, value) in [("GIT_DIFF_OPTS", "-u0"), ("GIT_EXTERNAL_DIFF", "no-such-differ-anywhere")]
    {
        let mut run = bin();
        run.current_dir(&repo.root).env(key, value).arg("diff");
        if run.output().unwrap().stdout != plain.as_bytes() {
            reached.push(key);
        }
    }
    assert_eq!(reached, [""; 0], "these reached the answer");
}

// Mutation that fails it: a file listed with no counts waited for in the patch.
#[test]
fn a_file_whose_time_moved_and_whose_text_did_not_is_no_change() {
    let repo = Repo::new(100);
    repo.commit(&[("a", "one\n")]);
    // under which git does not look whether the text is the same before it lists the file
    configured(&repo.root, "diff.autoRefreshIndex", "false");
    let file = std::fs::File::options()
        .append(true)
        .open(repo.root.join("a"))
        .unwrap();
    file.set_modified(std::time::SystemTime::UNIX_EPOCH)
        .unwrap();
    assert_eq!(repo.printed(&[]), "no change\n");
}

// Mutation that fails it: the paths of a call read as the environment has it, by which this one names
// nothing that changed, or another file too.
#[test]
fn a_path_means_itself_whatever_the_environment_says_of_paths() {
    let repo = Repo::new(4000);
    repo.commit(&[("a", "one\n"), ("A", "one\n")]);
    repo.write("a", "two\n");
    repo.write("A", "two\n");
    let plain = repo.printed(&["a"]);
    assert!(plain.starts_with("diff --git a/a b/a\n"), "{plain}");
    assert_eq!(plain.matches("diff --git").count(), 1, "{plain}");
    let mut reached = Vec::new();
    for key in ["GIT_LITERAL_PATHSPECS", "GIT_ICASE_PATHSPECS"] {
        let mut run = bin();
        run.current_dir(&repo.root)
            .env(key, "1")
            .args(["diff", "a"]);
        if run.output().unwrap().stdout != plain.as_bytes() {
            reached.push(key);
        }
    }
    assert_eq!(reached, [""; 0], "these reached the answer");
}
