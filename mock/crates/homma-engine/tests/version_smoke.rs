//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! `homma --version` through the binary: the revision the build was handed as
//! `RENKI_REVISION`, or the crate's version where it was handed none.
//!
//! The test is built by the same cargo run as the binary, so it reads the same
//! variable: run with `RENKI_REVISION` set it checks the revision is printed,
//! run without it checks the fallback.

mod support;
use support::bin;

// Mutation: `--version` printing the crate's version whatever the build was
// handed prints `0.0.0` in a build that named a revision.
#[test]
fn the_version_is_the_revision_the_build_named_or_the_crates_own() {
    let want = option_env!("RENKI_REVISION").unwrap_or(env!("CARGO_PKG_VERSION"));
    bin()
        .arg("--version")
        .assert()
        .success()
        .stdout(format!("homma {want}\n"));
}
