//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Places an answer names in a form of its own: a bracket that shares half of a range, a number written
//! another way beside a name, and a name that ends a sentence.

use super::tests::over_paths;

/// Holds an answer of `said` to being refused for a place that stands in it.
fn refused(said: &str) {
    let why = over_paths(&format!("beta {said} is so [1:1].")).expect_err(said);
    // The second is what is said of a bracket that begins as a place does, and holds none a quote names.
    let named = ["stands in it as a place", "a place it quotes nothing of"];
    assert!(named.iter().any(|w| why.contains(w)), "{said}: {why}");
}

/// Holds an answer of `said` to being printed with it as it is.
fn printed_as_it_is(said: &str) {
    let out = over_paths(&format!("beta {said} is so [1:1]."));
    assert!(
        out.as_ref().is_ok_and(|out| out.contains(said)),
        "{said}: {out:?}"
    );
}

// Mutation that fails it: every bracket of a range taken out before the others are paired, so one that is
// left has no other half and what is in it is read by nothing.
#[test]
fn a_bracket_whose_other_half_is_a_range_s_is_a_bracket() {
    for said in [
        "[see 1:9 (5, 9]",
        "[0, 5) and 2:7]",
        "[\"alpha\", 1:99 (5, 9]",
        "[other.md:5 (5, 9]",
        "[1, 2) kept 5:7]",
        "[see [1:1] of other.md:5 (5, 9]",
        "[0, 5) and [see 1:9 (5, 9]",
    ] {
        refused(said);
    }
    // Two whole ranges, whatever stands between, and one that shares with a bracket holding no place.
    for said in [
        "[0, 5) holds 1:3 (5, 9]",
        "[0, 5) of other.md:5 to (5, 9]",
        "[see (5, 9]",
        "`arr[` at 1:30 and other.md:5",
        "[0, 5) and x]",
    ] {
        printed_as_it_is(said);
    }
}

// Mutation that fails it: any one form of a number left out.
#[test]
fn a_number_beside_a_name_is_a_line_in_each_way_it_is_written() {
    for said in [
        "[other.md: #5]",
        "[other.md: no. 5]",
        "[other.md: **5**]",
        "[other.md: `5`, the end]",
        "[other.md: #5; b.rs]",
        "[one.md: 5]",
        "[src/deep/one.md: 5]",
        "[./one.md: 5]",
        "[one.md: 5-7]",
        "[one.md: 5 and 7]",
        "[other.md: #5-7]",
        "[other.md: `5-7`]",
        "[other.md:{5}]",
        "[other.md:L[5]]",
        "[other.md#L`5`]",
        "[other.md (L5-7)]",
        "one.md:{99}",
        "one.md (L99-102)",
        "one.md (L99-L102)",
        "one.md#L`99`",
        "one.md:L[99]",
        "one.md, `line 99`",
        "one.md (`line 99`)",
        "one.md, **lines 99-102**",
        "one.md, line (99, column 5)",
        "one.md:(99, col 5)",
        // With the word for a line a range is of lines.
        "one.md, lines [99, 102) say so",
        "one.md, line [99, 100) says so",
        "one.md, lines (99, 102] say so",
        "lines [99, 102) of one.md",
        "[other.md lines [99, 102)]",
        "[line [99, 102) of one.md]",
        // Each may be a text's own, and is written as a line is.
        "one.md: `L1`",
        "one.md:(3) alpha",
    ] {
        refused(said);
    }
}

// Mutation that fails it: a number after a colon and a blank read as a line wherever it stands, or a range
// beside a name as one.
#[test]
fn a_count_or_a_range_beside_a_name_is_no_line_of_it() {
    for said in [
        "one.md: 5 of them",
        "one.md: #5 is open",
        "[other.md: 5 of them]",
        "[Node.js: 20] and [other.md: 5]",
        "[rust-lang/rust: #1234]",
        "a slice `[^` at 1:3 and the range (5, 9]",
        "lines [0, 5) and 1:3",
        "[other.md: **5** lines]",
        "one.md:[0, 5)",
        "one.md:(0, 5]",
        "other.md:[0, 5)",
        "one.md, `line 99 of it`",
        "one.md {alpha}",
    ] {
        printed_as_it_is(said);
    }
}

// Mutation that fails it: every word of short parts taken for one cut short.
#[test]
fn a_name_that_ends_a_sentence_is_a_file_and_a_word_cut_short_is_none() {
    for said in [
        "[line 5 of X.Rs.]",
        "[X.Rs. line 5]",
        "[A.Py. line 5]",
        "[Go.Md. line 5]",
        "[line 5 of Ab.Cd.]",
    ] {
        refused(said);
    }
    for said in ["[Ph.D. line 5]", "[M.Sc. line 5]", "[B.Ed. line 5]", "[e.g. line 5]"] {
        printed_as_it_is(said);
    }
}
