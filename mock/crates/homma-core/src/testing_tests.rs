//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! That the tests of the release and the swap start git through the one helper there is for it.

use super::*;

#[test]
fn a_test_of_the_release_or_the_swap_starts_no_git_of_its_own() {
    // Mutation: a fixture whose git keeps the variables of the hook the tests were started from.
    // What is left out is the reader of git itself and the tests that ask what it keeps from one.
    let found = starts_git_itself(
        &["src/release", "src/swap", "src/swap.rs", "src/save.rs"],
        &[
            "release/git.rs",
            "git/vars.rs",
            "git_tests.rs",
            "git_local_vars_tests.rs",
            "git_named_tests.rs",
        ],
    );
    assert_eq!(found, Vec::<String>::new());
    // the control: each of the ways is found where it is
    let kept = starts_git_itself(
        &["src/release/git.rs", "src/release/git_named_tests.rs"],
        &[],
    );
    assert!(kept.len() > 2, "{kept:?}");
}

#[test]
fn a_tests_git_answers_for_its_own_directory_whatever_a_hook_handed_on() {
    // Mutation: either of the two started with the environment as it is.
    let Some(own) = homma_fixture::own_process() else {
        return;
    };
    let (mine, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    for dir in [&mine, &other] {
        init_repo(dir.path());
    }
    for (key, value) in a_hook_s_variables(other.path()) {
        // SAFETY: this test's own process, and the test has started no thread.
        unsafe { own.set_var(key, value) };
    }
    let here = mine.path().canonicalize().unwrap();
    let asked = ["rev-parse", "--show-toplevel"];
    assert_eq!(git(mine.path(), &asked), here.to_str().unwrap());
    let by_command = git_command().current_dir(mine.path()).args(asked).output();
    let said = String::from_utf8(by_command.unwrap().stdout).unwrap();
    assert_eq!(said.trim(), here.to_str().unwrap());
}
