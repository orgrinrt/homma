//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The lines the build refuses, since the reader would: `Line` holds what is known where a line is
//! written, and a loosened bound would build a line that is refused only once somebody types it.

/// `refused` does not compile, beside the lines that differ from each of them in one thing and do.
/// The one that builds is what has the fixtures built whole, which a bound held by an assertion needs.
#[test]
fn a_line_the_reader_would_refuse_does_not_build_and_the_same_line_put_right_does() {
    let t = trybuild::TestCases::new();
    t.pass("tests/refused/line/lines_that_build.rs");
    t.compile_fail("tests/refused/line/a_*.rs");
    t.compile_fail("tests/refused/line/an_*.rs");
    t.compile_fail("tests/refused/line/one_*.rs");
}
