//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat bind` over a standing record: a bind that finds no role
//! leaves a session with no binding and exits 0, and every refused bind
//! removes the record it would have replaced and exits 1, so no later verb
//! answers from the seat of an earlier start.

mod support;

use std::path::Path;

use support::seats::{content, put, record, run_git, seat, text};

/// The fixture with the role `coordinator` bound.
fn bound() -> tempfile::TempDir {
    let d = content(None);
    let out = seat(d.path(), None, &["bind", "--role", "coordinator"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(record(d.path()).is_some());
    d
}

/// `may-dispatch` answers as for a session with no binding.
fn answers_unbound(root: &Path) {
    let out = seat(root, None, &["may-dispatch", "reviewer"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("no seat is bound"), "{}", text(&out));
}

#[test]
fn a_bind_that_finds_no_role_says_so_exits_0_and_leaves_no_record() {
    let d = bound();
    let out = seat(d.path(), None, &["bind"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    let said = String::from_utf8(out.stdout).unwrap();
    assert_eq!(said.lines().count(), 1, "{said}");
    assert!(said.contains("no seat is bound"), "{said}");
    assert_eq!(record(d.path()), None);
    answers_unbound(d.path());
}

#[test]
fn a_bind_that_finds_no_role_is_not_stopped_by_a_row_file_differing_from_the_head() {
    let d = bound();
    let file = d.path().join("registry/classes.toml");
    let mut rows = std::fs::read_to_string(&file).unwrap();
    rows.push_str("\n# an edit not committed\n");
    std::fs::write(file, rows).unwrap();
    let out = seat(d.path(), None, &["bind"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    let said = String::from_utf8(out.stdout).unwrap();
    assert_eq!(said.lines().count(), 1, "{said}");
    assert!(said.contains("no seat is bound"), "{said}");
    assert_eq!(record(d.path()), None);
}

#[test]
fn a_bind_that_finds_no_role_still_refuses_an_untracked_layer_s_table() {
    let d = bound();
    put(
        d.path(),
        "homma.local.toml",
        "[surface]\nlists = { a = \"lists/a.json\" }\n",
    );
    let out = seat(d.path(), None, &["bind"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert_eq!(record(d.path()), None);
}

#[test]
fn every_refused_bind_over_a_standing_record_removes_it_and_exits_1() {
    type Refuse = fn(&Path) -> std::process::Output;
    let cases: [(&str, Refuse); 6] = [
        ("a layer that does not read", |root| {
            put(root, "homma.local.toml", "[session\n");
            seat(root, None, &["bind", "--role", "coordinator"])
        }),
        ("a row file differing from the head", |root| {
            let file = root.join("registry/classes.toml");
            let mut rows = std::fs::read_to_string(&file).unwrap();
            rows.push_str("\n# an edit not committed\n");
            std::fs::write(file, rows).unwrap();
            seat(root, None, &["bind", "--role", "coordinator"])
        }),
        ("an untracked layer's table", |root| {
            put(
                root,
                "homma.local.toml",
                "[surface]\nlists = { a = \"lists/a.json\" }\n",
            );
            seat(root, None, &["bind", "--role", "coordinator"])
        }),
        ("a role no row answers", |root| {
            seat(root, None, &["bind", "--role", "nobody"])
        }),
        ("an empty variable", |root| seat(root, Some(""), &["bind"])),
        ("a clash", |root| {
            let file = root.join("registry/seats.toml");
            let mut rows = std::fs::read_to_string(&file).unwrap();
            rows.push_str(
                "\n[[role]]\nid = \"clashing\"\ndescription = \"Forms a seat whose classes \
                 clash.\"\nclasses = [\"coordinator\", \"reviewer\"]\n",
            );
            std::fs::write(file, rows).unwrap();
            run_git(root, &["commit", "-qam", "a clashing role"]);
            seat(root, None, &["bind", "--role", "clashing"])
        }),
    ];
    for (what, refuse) in cases {
        let d = bound();
        let out = refuse(d.path());
        assert_eq!(out.status.code(), Some(1), "{what}: {}", text(&out));
        assert_eq!(record(d.path()), None, "{what}: the record stands");
        answers_unbound(d.path());
    }
}
