//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A member's git directory is asked of the member named, whatever variables
//! git handed the hook homma runs in.

use homma_core::release::sh;

use super::git;

#[test]
fn a_member_s_git_directory_is_asked_of_the_member_named() {
    if !homma_fixture::own_process(
        module_path!(),
        "a_member_s_git_directory_is_asked_of_the_member_named",
    ) {
        return;
    }
    let t = tempfile::tempdir().unwrap();
    for d in ["ours", "other"] {
        let out = sh::run(t.path(), "git", &["init", "--quiet", d]).unwrap();
        assert!(out.ok(), "{}", out.log());
    }
    let ours = t.path().join("ours");
    let before = git(&ours, &["rev-parse", "--absolute-git-dir"]).unwrap();
    // SAFETY: this is the process `own_process` started for this test alone,
    // on one thread.
    unsafe { homma_core::testing::hand_a_hook_s_variables(&t.path().join("other")) };
    assert_eq!(
        git(&ours, &["rev-parse", "--absolute-git-dir"]).unwrap(),
        before
    );
}
