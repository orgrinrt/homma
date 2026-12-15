//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `[start] found_seconds` and `[start] floor_programs`: the seconds the listing of what lies under
//! the roots may take, and the names of the programs a removal never takes.

use homma_api::StartConfig;

fn table(text: &str) -> Result<StartConfig, toml::de::Error> {
    toml::from_str(text)
}

// Mutation: a key read as it is written reads zero, which would end the listing before it began,
// and fails the first assertion; a default other than none, since an unset key lists nothing, fails
// the second; a key left out of the table fails the parse of the third.
#[test]
fn a_found_budget_of_zero_is_refused_naming_the_key_and_none_is_the_default() {
    let line = table("found_seconds = 0\n")
        .unwrap_err()
        .message()
        .to_string();
    assert!(line.contains("`[start] found_seconds`"), "{line}");
    assert!(!line.contains('\n'), "one line: {line:?}");
    assert_eq!(table("").unwrap().found_seconds, None);
    assert_eq!(
        table("found_seconds = 12\n").unwrap().found_seconds,
        Some(12)
    );
    assert!(table("found_seconds = -1\n").is_err());
}

// Mutation: a key not read, or read as one text, fails the second assertion; a default list other
// than none fails the first.
#[test]
fn the_floor_programs_are_read_as_written_and_none_where_unset() {
    assert_eq!(table("").unwrap().floor_programs, None);
    assert_eq!(
        table("floor_programs = [\"git\", \"sh\"]\n")
            .unwrap()
            .floor_programs,
        Some(vec!["git".to_string(), "sh".to_string()])
    );
    assert!(table("floor_programs = \"git\"\n").is_err());
}
