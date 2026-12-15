//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat given --against` in a session with no seat bound: with no id it compares nothing and
//! exits 2, 1 being a difference, so a check taking 0 alone as equal never passes over a comparison
//! that was not made; with an id it composes that seat and compares, bound or not.

mod support;

use std::path::Path;

use support::seats::{put, run_git, text};
use support::surface::{PRESENT, given};

/// The line the verb prints where no seat is bound.
const NONE_BOUND: &str = "no seat is bound, so nothing is given\n";

/// The fixture committed, with no seat bound, and a file of the user settings under its root that a
/// seat's would differ from.
fn unbound() -> (tempfile::TempDir, std::path::PathBuf) {
    let d = tempfile::tempdir().unwrap();
    for (rel, body) in PRESENT {
        put(d.path(), rel, body);
    }
    put(d.path(), ".gitignore", support::seats::IGNORED);
    run_git(d.path(), &["init", "-q"]);
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-q", "-m", "rows"]);
    let file = d.path().join("against.json");
    std::fs::write(&file, "{}\n").unwrap();
    (d, file)
}

fn against(root: &Path, file: &Path, args: &[&str]) -> std::process::Output {
    given(
        root,
        "text",
        &[args, &["--against", file.to_str().unwrap()]].concat(),
    )
}

#[test]
fn given_against_with_no_seat_bound_exits_two_with_one_line_and_compares_nothing() {
    let (d, file) = unbound();
    let before = std::fs::read(&file).unwrap();
    let out = against(d.path(), &file, &[]);
    // Mutation: the exit left at 0 or 1, the code of equal or of a difference, passes a check that
    // took 0 alone as equal over a comparison that was not made.
    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
    // Mutation: a comparison made against the rows at the head prints a difference line instead.
    assert_eq!(text(&out), NONE_BOUND);
    assert_eq!(std::fs::read(&file).unwrap(), before);
}

#[test]
fn given_without_against_and_no_seat_bound_still_exits_zero() {
    let (d, _) = unbound();
    let out = given(d.path(), "text", &[]);
    // Mutation: the exit of 2 moved to the print alone, which compares nothing and fails nothing.
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(text(&out), NONE_BOUND);
}

#[test]
fn given_against_with_an_id_compares_whether_or_not_a_seat_is_bound() {
    let (d, file) = unbound();
    for id in ["builder_seat", "builder"] {
        let out = against(d.path(), &file, &[id]);
        // Mutation: an id read as no seat exits 2 with the line that none is bound; a comparison
        // made names each path that differs, and exits 1.
        assert_eq!(out.status.code(), Some(1), "{id}: {}", text(&out));
        assert_ne!(text(&out), NONE_BOUND, "{id}");
        assert!(text(&out).contains("missing"), "{id}: {}", text(&out));
    }
}
