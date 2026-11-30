//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The match on a line and the write of a planned line, against a directory.

use super::*;

fn v(s: &str) -> Version {
    s.parse().unwrap()
}

fn x() -> Vec<Moving> {
    vec![Moving {
        name: "x".into(),
        dir:  ".".into(),
    }]
}

#[test]
fn a_match_is_bounded_before_by_a_name_and_after_by_a_version() {
    // Mutation: an unbounded find takes the suffix of a longer name and the
    // prefix of a pre-release.
    assert_eq!(bounded("x = \"0.1.0\"", "x = \"0.1.0\""), vec![0]);
    assert!(bounded("my-x = \"0.1.0\"", "x = \"0.1.0\"").is_empty());
    assert!(bounded("my_x = \"0.1.0\"", "x = \"0.1.0\"").is_empty());
    assert!(bounded("cargo add x@0.1.0-rc.1", "x@0.1.0").is_empty());
    assert!(bounded("cargo add x@0.1.0.1", "x@0.1.0").is_empty());
    assert_eq!(bounded("cargo add x@0.1.0`", "x@0.1.0"), vec![10]);
    assert_eq!(
        replace_bounded("x@0.1.0 or x@0.1.0-rc.1", "x@0.1.0", "x@0.1.1"),
        "x@0.1.1 or x@0.1.0-rc.1"
    );
}

#[test]
fn a_line_already_moved_is_not_moved_again() {
    // Mutation: an apply that writes the planned line whatever it holds
    // would move a line a stopped run already moved, or count it as written.
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("README.md"), "x = \"0.1.0\"\r\nend\n").unwrap();
    let moved = planned(d.path(), &x(), &v("0.1.0"), &v("0.1.1")).unwrap();
    assert_eq!(moved.len(), 1);
    assert_eq!(moved[0].to_string(), "README.md:1 x 0.1.0 to 0.1.1");
    assert_eq!(apply(d.path(), &moved).unwrap(), vec![
        "README.md".to_string()
    ]);
    // the line ending is kept
    assert_eq!(
        std::fs::read_to_string(d.path().join("README.md")).unwrap(),
        "x = \"0.1.1\"\r\nend\n"
    );
    assert!(apply(d.path(), &moved).unwrap().is_empty());
    assert!(
        planned(d.path(), &x(), &v("0.1.0"), &v("0.1.1"))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_member_reads_its_own_release_toml_and_an_empty_array_moves_nothing() {
    // Mutation: reading the root's `release.toml` for a member moves the
    // member's readme though its own setting turns it off.
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir(d.path().join("m")).unwrap();
    std::fs::write(d.path().join("m/README.md"), "m = \"0.1.0\"\n").unwrap();
    let m = vec![Moving {
        name: "m".into(),
        dir:  "m".into(),
    }];
    let moved = planned(d.path(), &m, &v("0.1.0"), &v("0.2.0")).unwrap();
    assert_eq!(moved[0].file, "m/README.md");
    std::fs::write(d.path().join("m/release.toml"), "version-lines = []\n").unwrap();
    assert!(
        planned(d.path(), &m, &v("0.1.0"), &v("0.2.0"))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_release_toml_that_does_not_read_refuses() {
    // Mutation: an unreadable setting taken as unset moves the default.
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("release.toml"),
        "version-lines = [\"README.md\"]\n",
    )
    .unwrap();
    assert!(matches!(
        planned(d.path(), &x(), &v("0.1.0"), &v("0.1.1")),
        Err(LinesError::Unread { .. })
    ));
    std::fs::write(
        d.path().join("release.toml"),
        "version-lines = [{ file = \"README.md\", line = \"{version} {version}\" }]\n",
    )
    .unwrap();
    assert!(matches!(
        planned(d.path(), &x(), &v("0.1.0"), &v("0.1.1")),
        Err(LinesError::Pattern { .. })
    ));
}
