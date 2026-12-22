//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The check's own pattern over the files of this repository.

use super::*;

#[test]
fn no_tracked_file_of_this_repository_holds_a_token_shape() {
    // Mutation: a fixture written whole in a test, which a release would then be warned of.
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let top = git::trimmed(here, &["rev-parse", "--show-toplevel"]).unwrap();
    let out = git::named(
        Path::new(&top),
        &["grep", "-I", "-l", "-E", SECRET_PATTERN],
        &[],
        None,
    )
    .unwrap();
    // git grep answers 1 for no match and more for a read that failed; paths only, never a line
    assert_eq!(
        (out.status, out.stdout.as_str()),
        (Some(1), ""),
        "these files hold a token shape; build it where the test uses it: {}",
        out.stderr
    );
}
