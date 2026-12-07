//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The clone a directory hangs off and the git directory a verb keeps its own
//! files under are asked of the repository named, whatever variables git
//! handed the hook homma runs in.

use std::path::Path;

use homma_core::release::sh;

use super::{clone_of, homma_dir};

fn repo(at: &Path) {
    for args in [
        &["init", "--quiet", "-b", "main"][..],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "--quiet",
            "--allow-empty",
            "-m",
            "first",
        ][..],
    ] {
        let out = sh::run(at, "git", args).unwrap();
        assert!(out.ok(), "{}", out.log());
    }
}

#[test]
fn the_clone_and_the_git_directory_are_asked_of_the_repository_named() {
    if !homma_fixture::own_process(
        module_path!(),
        "the_clone_and_the_git_directory_are_asked_of_the_repository_named",
    ) {
        return;
    }
    let t = tempfile::tempdir().unwrap();
    let (ours, other) = (t.path().join("ours"), t.path().join("other"));
    for d in [&ours, &other] {
        std::fs::create_dir_all(d).unwrap();
        repo(d);
    }
    let before = (clone_of(&ours), homma_dir(&ours, "x"));
    assert_eq!(
        before.0.as_deref(),
        Some(ours.canonicalize().unwrap().as_path())
    );
    // SAFETY: this is the process `own_process` started for this test alone,
    // on one thread.
    unsafe { homma_core::testing::hand_a_hook_s_variables(&other) };
    assert_eq!((clone_of(&ours), homma_dir(&ours, "x")), before);
}
