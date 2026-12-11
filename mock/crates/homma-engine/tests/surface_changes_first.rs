//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface changes` on a content repository's first commit: there is
//! no head, so the commit being made is compared with no rows at all, every
//! row and every seat of it listed, and `--check` holds it to that list and the
//! blessing's words as it holds any other commit.

mod support;

use support::seats::{put, run_git, text};
use support::surface::{BLESSING, PRESENT, checked, edit, over};

/// The fixture's files staged in a repository with no commit, blessed.
fn staged_first() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    for (rel, t) in PRESENT {
        put(d.path(), rel, t);
    }
    edit(
        d.path(),
        "homma.toml",
        "[surface]\n",
        &format!("[surface]\nblessing = \"{BLESSING}\"\n"),
    );
    put(d.path(), ".gitignore", support::seats::IGNORED);
    run_git(d.path(), &["init", "-q"]);
    run_git(d.path(), &["add", "."]);
    d
}

#[test]
fn a_first_commit_lists_every_row_and_seat_it_adds() {
    let d = staged_first();
    let out = over(d.path(), &["changes"]);
    assert!(out.status.success(), "{}", text(&out));
    let said = text(&out);
    let watch = format!(
        "user hook registration added on PreToolUse for Bash runs {}/scripts/watch",
        d.path().display()
    );
    for line in [
        "fixtureModel added text",
        "builder_seat added permissions allow Read",
        "builder_seat added permissions deny Bash(rm:*)",
        "builder_seat added enabledMcpjsonServers allow notes",
        &watch,
    ] {
        assert!(said.lines().any(|l| l == line), "{line}: {said}");
    }
    assert!(
        !said
            .lines()
            .any(|l| l == "builder_seat added permissions allow Bash(rm:*)"),
        "a denied line is listed denied alone: {said}"
    );
    assert_eq!(said.lines().last(), Some(BLESSING), "{said}");
}

#[test]
fn a_first_commit_is_refused_without_the_list_and_passes_with_it_and_the_words() {
    let d = staged_first();
    let out = checked(d.path(), &format!("feat: the rows\n\n{BLESSING}\n"));
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let said = text(&out);
    let owed: Vec<&str> = said.lines().skip(1).collect();
    assert!(!owed.is_empty(), "{said}");
    let out = checked(
        d.path(),
        &format!("feat: the rows\n\n{}\n\n{BLESSING}\n", owed.join("\n")),
    );
    assert!(out.status.success(), "{}", text(&out));
}
