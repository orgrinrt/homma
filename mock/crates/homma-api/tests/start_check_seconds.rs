//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `[start] check_seconds`: how long a check with no limit of its own may run.

use homma_api::StartConfig;

fn table(text: &str) -> Result<StartConfig, toml::de::Error> {
    toml::from_str(text)
}

// Mutation: a key read as it is written reads zero, which would let a check that never ends hold
// the session's calls for good, and fails the first assertion; a default other than six hundred
// seconds, or a key read as another unit, fails the next three; a key left out of the table fails
// the parse of the last.
#[test]
fn a_check_bound_of_zero_is_refused_naming_the_key_and_six_hundred_is_the_default() {
    let line = table("check_seconds = 0\n")
        .unwrap_err()
        .message()
        .to_string();
    assert!(line.contains("`[start] check_seconds`"), "{line}");
    assert!(!line.contains('\n'), "one line: {line:?}");
    assert_eq!(table("").unwrap().check_seconds, None);
    assert_eq!(table("").unwrap().check_seconds(), 600);
    assert_eq!(table("check_seconds = 7\n").unwrap().check_seconds(), 7);
    assert!(table("check_seconds = -1\n").is_err());
    assert_eq!(
        table("check_seconds = 90\n").unwrap().check_seconds,
        Some(90)
    );
}
