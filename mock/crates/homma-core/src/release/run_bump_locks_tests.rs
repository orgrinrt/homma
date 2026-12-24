//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The locks a bump moves, over cargo itself, and what a lock that does not move does to it.

use super::*;

#[test]
fn a_trunk_of_two_cargo_workspaces_builds_locked_after_the_bump() {
    // Mutation: an update at the root alone leaves `mock/Cargo.lock` naming x at 0.1.0, and the
    // second build refuses; one over every lock fails on the experiment's.
    let f = two_workspaces();
    let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
    let changed = f.git(&["show", "--name-only", "--format=", &done.bump_sha]);
    let mut changed: Vec<&str> = changed.lines().collect();
    changed.sort_unstable();
    assert_eq!(changed, [
        "CHANGELOG.md",
        "Cargo.lock",
        "Cargo.toml",
        "mock/Cargo.lock"
    ]);
    assert_eq!(read(&f, "notes/apart/Cargo.lock"), APART);

    let trunk = tempfile::tempdir().unwrap();
    let origin = f.origin().to_str().unwrap();
    let cloned = crate::testing::git_at(trunk.path(), &[
        "clone", "--quiet", "-b", "dev", origin, ".",
    ]);
    assert!(cloned.unwrap().ok());
    let target = trunk.path().join("target");
    for dir in [".", "mock"] {
        let built = sh::run_with_env(
            &trunk.path().join(dir),
            "cargo",
            &["build", "--locked", "--offline"],
            &[("CARGO_TARGET_DIR", target.to_str().unwrap())],
        )
        .unwrap();
        assert!(built.ok(), "{dir}: {}", built.log());
    }
}

#[test]
fn a_lock_whose_update_fails_refuses_the_bump_and_leaves_the_tree_as_it_was() {
    // Mutation: the answer dropped commits the lock at the old version beside the new manifest; a
    // refusal without the tree put back leaves the manifest and the root's lock moved.
    let f = two_workspaces();
    let before = stood(&f);
    let said = patch(&f, &Updating::failing(Some("mock")), false)
        .unwrap_err()
        .to_string();
    assert!(
        said.contains("mock/Cargo.lock") && said.contains(SAID),
        "{said}"
    );
    assert_eq!(stood(&f), before);
    assert!(!f.root().join("CHANGELOG.md").exists());
}

#[test]
fn a_root_lock_whose_update_fails_refuses_the_bump() {
    // Mutation: the answer of the root's update dropped, as it was, commits the old lock.
    let f = two_workspaces();
    let before = stood(&f);
    let root = f.root().file_name().unwrap().to_str().unwrap().to_string();
    let runner = Updating::failing(Some(Box::leak(root.into_boxed_str())));
    let said = patch(&f, &runner, false).unwrap_err().to_string();
    assert!(said.contains("Cargo.lock") && said.contains(SAID), "{said}");
    assert_eq!(stood(&f), before);
}

#[test]
fn a_lock_the_root_ignores_moves_and_is_not_committed_and_goes_back_with_a_refusal() {
    // Mutation: the lock named on the commit is refused by git, which ignores it; one left where
    // it was refuses the publish under `--locked`; and one not looked at stays moved.
    let f = two_workspaces();
    f.git(&["rm", "--quiet", "--cached", "Cargo.lock"]);
    put(&f, ".gitignore", "/Cargo.lock\n");
    land(&f);
    let was = read(&f, "Cargo.lock");
    let before = stood(&f);
    patch(&f, &Updating::failing(Some("mock")), false).unwrap_err();
    assert_eq!(stood(&f), before);
    assert_eq!(read(&f, "Cargo.lock"), was);

    let done = patch(&f, &Updating::new(), false).unwrap().unwrap();
    let changed = f.git(&["show", "--name-only", "--format=", &done.bump_sha]);
    assert!(!changed.lines().any(|l| l == "Cargo.lock"), "{changed}");
    assert!(read(&f, "Cargo.lock").contains("version = \"0.1.1\""));
}

#[test]
fn a_run_whose_version_does_not_move_moves_no_lock_and_runs_no_command() {
    // Mutation: both planned whatever the version does.
    let f = two_workspaces();
    put(&f, "release.toml", "pre-release-hook = \"make-it\"\n");
    put(
        &f,
        "Cargo.toml",
        "[package]\nname = \"x\"\nversion = \"0.1.1\"\nedition = \"2021\"\n",
    );
    land(&f);
    let plan = patch(&f, &Updating::new(), true).unwrap().unwrap_err();
    assert_eq!(plan.current, plan.next);
    assert!(plan.locks.is_empty() && plan.hooks.is_empty(), "{plan}");
}

#[test]
fn a_lock_is_moved_with_nothing_fetched() {
    // Mutation: an update that may fetch moves versions nobody asked for.
    let f = Fixture::new();
    put(&f, "Cargo.lock", &lock_of(&[("x", "")]));
    land(&f);
    let tip = f.git(&["rev-parse", "dev"]);
    let runner = Fake(RefCell::new(Vec::new()));
    let forge = Recorder::default();
    let p = published();
    let w = client(&forge);
    release(
        &setup(&runner, &w, &p, "dev"),
        f.root(),
        Level::Patch,
        Some(&green_run(&tip)),
        false,
    )
    .unwrap()
    .unwrap();
    let ran = runner.0.borrow();
    assert!(
        ran.iter()
            .any(|l| l == "cargo update --workspace --offline"),
        "{ran:?}"
    );
}
