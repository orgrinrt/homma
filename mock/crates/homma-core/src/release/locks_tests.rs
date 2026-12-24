//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! Which locks of a repository a bump moves.

use homma_api::Version;

use super::*;
use crate::release::workspace;

fn repo(files: &[(&str, &str)]) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    for (path, text) in files {
        let at = d.path().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    for args in [vec!["init", "--quiet"], vec!["add", "."]] {
        assert!(crate::testing::git_at(d.path(), &args).unwrap().ok());
    }
    d
}

fn moved(d: &tempfile::TempDir) -> Vec<String> {
    let layout = workspace::layout(d.path(), RepoKind::Crate, "x").unwrap();
    moving(d.path(), RepoKind::Crate, &layout, &Version::new(0, 1, 0)).unwrap()
}

/// A lock whose one package is `name`, with `rest` after its version.
fn lock(name: &str, rest: &str) -> String {
    format!("version = 3\n\n[[package]]\nname = \"{name}\"\nversion = \"0.1.0\"\n{rest}")
}

const FROM_A_REGISTRY: &str =
    "source = \"registry+https://github.com/rust-lang/crates.io-index\"\n";
const OTHER: &str = "[package]\nname = \"other\"\nversion = \"0.1.0\"\n\n[workspace]\n";

#[test]
fn a_member_that_never_publishes_moves_the_lock_that_names_it() {
    // Mutation: the packages read off the ones a registry is sent leave out `inner`, whose version
    // the root's bump moves all the same.
    let d = repo(&[
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"inner\", \"apart\"]\n\n[workspace.package]\nversion = \"0.1.0\"\n",
        ),
        (
            "inner/Cargo.toml",
            "[package]\nname = \"inner\"\nversion.workspace = true\npublish = false\n",
        ),
        (
            "apart/Cargo.toml",
            "[package]\nname = \"apart\"\nversion = \"3.0.0\"\n",
        ),
        ("a/Cargo.toml", OTHER),
        ("a/Cargo.lock", &lock("inner", "")),
        ("b/Cargo.toml", OTHER),
        ("b/Cargo.lock", &lock("apart", "")),
    ]);
    // `apart` carries a version of its own, which the bump does not write
    assert_eq!(moved(&d), ["a/Cargo.lock"]);
}

#[test]
fn a_sets_primary_moves_the_locks_that_name_it_and_a_rider_none() {
    // Mutation: every member read as moving moves the lock that names the rider alone.
    let d = repo(&[
        ("Cargo.toml", "[workspace]\nmembers = [\"x\", \"rider\"]\n"),
        ("Cargo.lock", &lock("x", "")),
        (
            "x/Cargo.toml",
            "[package]\nname = \"x\"\nversion = \"0.1.0\"\n",
        ),
        (
            "rider/Cargo.toml",
            "[package]\nname = \"rider\"\nversion = \"0.1.0\"\n",
        ),
        ("a/Cargo.toml", OTHER),
        ("a/Cargo.lock", &lock("x", "")),
        ("b/Cargo.toml", OTHER),
        ("b/Cargo.lock", &lock("rider", "")),
    ]);
    assert_eq!(moved(&d), ["Cargo.lock", "a/Cargo.lock"]);
}

#[test]
fn a_lock_that_takes_the_package_from_a_registry_or_has_no_manifest_or_is_not_tracked_stays() {
    // Mutation: a name matched without its source moves a workspace that never sees the bump; a
    // lock with no manifest beside it has no workspace cargo could update; and one of a package
    // that only shares the name, at a version of its own, is none the bump breaks.
    let root = "[package]\nname = \"x\"\nversion = \"0.1.0\"\n";
    let d = repo(&[
        ("Cargo.toml", root),
        ("registry/Cargo.toml", OTHER),
        ("registry/Cargo.lock", &lock("x", FROM_A_REGISTRY)),
        ("bare/Cargo.lock", &lock("x", "")),
        ("broken/Cargo.toml", OTHER),
        ("broken/Cargo.lock", "[[package]\nname = \"x\"\n"),
        ("elder/Cargo.toml", OTHER),
        ("elder/Cargo.lock", &lock("x", "").replace("0.1.0", "7.0.0")),
        ("taken/Cargo.toml", OTHER),
        ("taken/Cargo.lock", &lock("x", "")),
    ]);
    std::fs::create_dir(d.path().join("new")).unwrap();
    std::fs::write(d.path().join("new/Cargo.toml"), OTHER).unwrap();
    std::fs::write(d.path().join("new/Cargo.lock"), lock("x", "")).unwrap();
    assert_eq!(moved(&d), ["taken/Cargo.lock"]);
}

#[test]
fn a_repository_with_no_crate_moves_none() {
    let d = repo(&[("Cargo.lock", &lock("x", ""))]);
    assert!(
        moving(
            d.path(),
            RepoKind::Deno,
            &Layout::Single,
            &Version::new(0, 1, 0)
        )
        .unwrap()
        .is_empty()
    );
}

#[test]
fn a_lock_that_must_move_and_is_not_checked_out_refuses_the_plan() {
    // Mutation: a lock read off the disk alone is passed over where a sparse checkout leaves it
    // out, and the trunk no longer builds under it.
    let d = repo(&[
        (
            "Cargo.toml",
            "[package]\nname = \"x\"\nversion = \"0.1.0\"\n",
        ),
        ("far/Cargo.toml", OTHER),
        ("far/Cargo.lock", &lock("x", "")),
        ("apart/Cargo.toml", OTHER),
        ("apart/Cargo.lock", &lock("other", "")),
    ]);
    for dir in ["far", "apart"] {
        std::fs::remove_dir_all(d.path().join(dir)).unwrap();
    }
    let said = moving(
        d.path(),
        RepoKind::Crate,
        &Layout::Single,
        &Version::new(0, 1, 0),
    )
    .unwrap_err()
    .to_string();
    assert!(said.contains("far/Cargo.lock"), "{said}");
}
