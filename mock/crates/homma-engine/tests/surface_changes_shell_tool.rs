//--------------------------------------------------------------------------------------------------  (x2)
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital

//! `homma surface changes` over a denial of leading words: its lines are a rule on the host's shell
//! tool, so they are written under `[start] shell_tool` as it stands at the commit read, and the
//! verb names the key where it is unset.

mod support;

use std::path::Path;

use support::seats::{run_git, seat, text};
use support::surface::{blessed, edit, over};

const DENIAL: &str = "[[denial]]\nid = \"no_restore\"\nreason = \"A restore overwrites work.\"\n\
                      instead = \"Copy the file aside first.\"\nwords = [\"git\", \"restore\"]\n\n\
                      [[seat_class]]\nid = \"building\"";

/// The fixture with the class `building` giving the denial of leading words `git restore`, and the
/// key `[start] shell_tool` set to `Bash` where `key` is true, committed over the blessed one.
fn changed(key: bool) -> tempfile::TempDir {
    let d = blessed();
    let root: &Path = d.path();
    edit(
        root,
        "registry/classes.toml",
        "denies = [\"no_etc_write\"]",
        "denies = [\"no_etc_write\", \"no_restore\"]",
    );
    edit(
        root,
        "registry/classes.toml",
        "[[seat_class]]\nid = \"building\"",
        DENIAL,
    );
    if key {
        edit(
            root,
            "homma.toml",
            "[session]",
            "[start]\nshell_tool = \"Bash\"\n\n[session]",
        );
    }
    run_git(root, &["add", "."]);
    run_git(root, &["commit", "-qm", "a change"]);
    d
}

// Mutation: the key not handed to the composed seat where `changes` reads a commit fails this one,
// the denial's line being left out or the read refused for want of the key.
#[test]
fn a_denial_of_leading_words_is_listed_under_the_shell_tool_the_commit_names() {
    let d = changed(true);
    let out = over(d.path(), &["changes", "HEAD~1..HEAD"]);
    assert!(out.status.success(), "{}", text(&out));
    let said = text(&out);
    assert!(
        said.lines()
            .any(|l| l == "builder_seat added permissions deny Bash(git restore *)"),
        "{said}"
    );
}

// Mutation: the key not handed to the composed seat where the present tree is read fails this one,
// which wants the refusal of the unset key and none once it is set.
#[test]
fn the_present_tree_is_read_under_the_shell_tool_its_config_names() {
    let unset = seat(changed(false).path(), None, &["check"]);
    assert!(
        text(&unset).contains("[start] shell_tool"),
        "{}",
        text(&unset)
    );
    let set = seat(changed(true).path(), None, &["check"]);
    assert!(!text(&set).contains("[start] shell_tool"), "{}", text(&set));
}

// Mutation: a default shell tool given where the key is unset fails this one, which wants the key
// named and no line written.
#[test]
fn a_denial_of_leading_words_with_the_shell_tool_unset_is_refused_naming_the_key() {
    let d = changed(false);
    let out = over(d.path(), &["changes", "HEAD~1..HEAD"]);
    let said = text(&out);
    assert!(said.contains("[start] shell_tool"), "{said}");
    assert!(!said.contains("git restore *"), "{said}");
}
