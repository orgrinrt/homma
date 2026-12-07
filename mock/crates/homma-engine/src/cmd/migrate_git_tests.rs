//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The mirror pushed is the repository named, whatever variables git handed
//! the hook homma runs in.

use homma_core::release::{git, sh};

use super::*;

#[test]
fn the_mirror_pushed_is_the_repository_named() {
    if !homma_fixture::own_process(module_path!(), "the_mirror_pushed_is_the_repository_named") {
        return;
    }
    let t = tempfile::tempdir().unwrap();
    let g = |cwd: &Path, args: &[&str]| {
        let out = sh::run(cwd, "git", args).unwrap();
        assert!(out.ok(), "{}", out.log());
    };
    for d in ["src", "other"] {
        g(t.path(), &["init", "--quiet", "-b", "main", d]);
        g(&t.path().join(d), &[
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
            d,
        ]);
    }
    g(t.path(), &["init", "--quiet", "--bare", "dest.git"]);
    let src = t.path().join("src");
    let dest = t.path().join("dest.git");
    let head = git::head(&src).unwrap();
    // SAFETY: this is the process `own_process` started for this test alone,
    // on one thread.
    unsafe { homma_core::testing::hand_a_hook_s_variables(&t.path().join("other")) };
    let url = format!("file://{}", dest.display());
    push_mirror(&src, &url, ForgeKind::Forgejo, None).unwrap();
    assert_eq!(git::sha(&dest, "main").unwrap(), head);
}
