//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start`: each reported miss handed once, by its id, to the program `[start] file` names,
//! its ids kept in a file of their own beside the record; printed and handed nowhere where the key
//! is unset.

mod support;

use std::path::Path;

use support::seats::{run_git, text};
use support::start::{TABLE, at, content, program, run, run_in, said};

/// What the program `scripts/file-miss` was handed, a line a call: the id, then the line.
fn filed(root: &Path) -> Vec<String> {
    std::fs::read_to_string(root.join("filed.log"))
        .map(|t| t.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

/// The fixture whose `file` program records what it is handed in `filed.log` under the root.
fn with_file() -> tempfile::TempDir {
    let table = format!("{TABLE}file = [\"scripts/file-miss\"]\n");
    let d = content(&table, "");
    program(
        d.path(),
        "scripts/file-miss",
        "printf '%s|%s\\n' \"$1\" \"$2\" >> filed.log",
    );
    d
}

#[test]
fn a_reported_miss_is_handed_to_the_program_with_its_id_and_its_line() {
    let d = with_file();
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let got = filed(d.path());
    assert_eq!(got.len(), 1, "{got:?}");
    let (id, line) = got[0].split_once('|').unwrap();
    assert_eq!(id, "FIXTURE_REGION");
    assert!(
        line.contains("FIXTURE_REGION") && line.contains("missing"),
        "{line}"
    );
}

#[test]
fn a_miss_is_handed_once_by_its_id_over_two_starts() {
    let d = with_file();
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    // A start that binds begins the record afresh and does not reset the file of ids.
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(at(d.path(), "resume").status.code(), Some(0));
    assert_eq!(filed(d.path()).len(), 1, "{:?}", filed(d.path()));
    assert!(d.path().join(".git/homma/start-filed").is_file());
}

#[test]
fn a_miss_that_is_not_there_is_handed_nowhere() {
    let d = with_file();
    let out = run(d.path(), &[], "{\"source\":\"startup\"}", &[(
        "FIXTURE_REGION",
        "north",
    )]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(filed(d.path()).is_empty(), "{:?}", filed(d.path()));
}

/// A produced row no `put` wrote and whose miss is to report, which the check prints as a produced
/// value that is missing.
const LATE_PRODUCED: &str = "\n[[surface_key]]\nid = \"late\"\nkey = [\"lateProduced\"]\nform = \"setting\"\nproduced = \
     true\nmiss = \"report\"\n";

#[test]
fn a_produced_value_that_is_missing_is_printed_and_never_handed_on() {
    let d = with_file();
    let overlay = d.path().join("registry/overlay.toml");
    let mut rows = std::fs::read_to_string(&overlay).unwrap();
    rows.push_str(LATE_PRODUCED);
    std::fs::write(&overlay, rows).unwrap();
    run_git(d.path(), &["commit", "-qam", "a produced row"]);
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(
        text(&out)
            .lines()
            .any(|l| l.contains("lateProduced") && l.contains("missing")),
        "the line is printed: {}",
        said(&out)
    );
    let ids: Vec<String> = filed(d.path())
        .iter()
        .map(|l| l.split('|').next().unwrap().to_string())
        .collect();
    assert_eq!(
        ids,
        ["FIXTURE_REGION"],
        "only the key set by hand is handed on"
    );
    let kept = std::fs::read_to_string(d.path().join(".git/homma/start-filed")).unwrap();
    assert_eq!(kept.lines().collect::<Vec<_>>(), ["FIXTURE_REGION"]);
}

#[test]
fn with_the_key_unset_a_reported_miss_is_printed_and_handed_nowhere() {
    let d = content(TABLE, "");
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(
        text(&out)
            .lines()
            .any(|l| l.contains("FIXTURE_REGION") && l.contains("missing")),
        "{}",
        said(&out)
    );
    assert!(!d.path().join(".git/homma/start-filed").exists());
    assert!(filed(d.path()).is_empty());
}

// Mutation: a file of ids kept in the common git directory for every tree hands the worktree's
// start nothing, since the main tree's start handed the miss already, which fails the second
// assertion.
#[test]
fn a_linked_worktree_keeps_its_own_file_of_the_misses_handed_on() {
    let d = with_file();
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(filed(d.path()).len(), 1, "{:?}", filed(d.path()));
    let parent = tempfile::tempdir().unwrap();
    let linked = parent.path().join("linked");
    run_git(d.path(), &[
        "worktree",
        "add",
        "-q",
        "-b",
        "linked",
        linked.to_str().unwrap(),
    ]);
    let start = || {
        let out = run_in(d.path(), &linked, None, &[], "{\"source\":\"startup\"}", &[
        ]);
        assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    };
    start();
    assert_eq!(
        filed(d.path()).len(),
        2,
        "the worktree hands the miss once on its own: {:?}",
        filed(d.path())
    );
    start();
    assert_eq!(filed(d.path()).len(), 2, "and not again at its next start");
    let own = run_git(&linked, &["rev-parse", "--absolute-git-dir"]);
    let kept = std::fs::read_to_string(Path::new(own.trim()).join("homma/start-filed")).unwrap();
    assert_eq!(kept.lines().collect::<Vec<_>>(), ["FIXTURE_REGION"]);
    let main = std::fs::read_to_string(d.path().join(".git/homma/start-filed")).unwrap();
    assert_eq!(main.lines().count(), 1, "the main tree's file is as it was");
}
