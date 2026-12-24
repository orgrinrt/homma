//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A lock under the directory of a member on a line of its own: whose change a change of it is.

use homma_api::Level;

use super::tests::{Repo, released};
use crate::release::plan::PlanError;

/// A lock of the workspace `fuzz`, which takes `t` and `t-p` by path, `t` at `version`, with `rest`
/// after its packages.
fn lock(version: &str, own: &str, rest: &str) -> String {
    format!(
        "version = 4\n\n[[package]]\nname = \"fuzz\"\nversion = \"0.0.0\"\ndependencies = [\n \"t\",\n \"t-p\",\n]\n\n[[package]]\nname = \"t\"\nversion = \"{version}\"\n\n[[package]]\nname = \"t-p\"\nversion = \"{own}\"\n{rest}"
    )
}

const FETCHED: &str = "\n[[package]]\nname = \"far\"\nversion = \"1.0.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n";

/// The repo after a release of `t-p`, whose directory holds a workspace `fuzz` of its own with its
/// lock, and a commit past it that sets that lock to `to`.
fn with_a_lock(to: &str) -> Repo {
    let r = Repo::new();
    r.write("t-p/fuzz/Cargo.lock", &lock("0.1.0", "0.0.1-rc.1", FETCHED));
    r.commit("test: fuzz it");
    released(&r);
    r.write("t-p/fuzz/Cargo.lock", to);
    r.write("lib.rs", "// t, changed\n");
    r.commit("chore: release 0.1.1");
    r
}

#[test]
fn a_nested_lock_the_repos_bump_moved_is_no_change_of_the_member_it_lies_under() {
    // Mutation: every path under the member's directory counted, and the plan after a bump refuses
    // over a member nobody touched.
    let r = with_a_lock(&lock("0.1.1", "0.0.1-rc.1", FETCHED));
    let plan = r.plan(Level::Patch).unwrap();
    assert!(plan.lines.is_empty(), "{plan}");
}

#[test]
fn a_nested_lock_that_changed_the_member_or_what_is_fetched_is_a_change_of_it() {
    // Mutation: no lock under the directory counted, whatever moved in it.
    for to in [
        lock("0.1.1", "0.0.1-rc.2", FETCHED),
        lock("0.1.1", "0.0.1-rc.1", &FETCHED.replace("1.0.0", "1.0.1")),
        "[[package".to_string(),
    ] {
        let said = with_a_lock(&to).plan(Level::Patch).unwrap_err();
        assert!(
            matches!(&said, PlanError::OwnUnmoved { name, .. } if name == "t-p"),
            "{to}: {said}"
        );
    }
}
