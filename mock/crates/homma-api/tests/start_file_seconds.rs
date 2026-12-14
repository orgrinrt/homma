//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `[start] file_seconds`: the one budget of a start for handing its failures on.

use homma_api::StartConfig;

fn table(text: &str) -> Result<StartConfig, toml::de::Error> {
    toml::from_str(text)
}

// Mutation: a key read as it is written reads zero, which would end every handing on before it
// began, and fails the first assertion; a default other than sixty seconds, or a key read as another
// unit, fails the next three; a key left out of the table fails the parse of the last.
#[test]
fn a_file_budget_of_zero_is_refused_naming_the_key_and_sixty_is_the_default() {
    let line = table("file_seconds = 0\n")
        .unwrap_err()
        .message()
        .to_string();
    assert!(line.contains("`[start] file_seconds`"), "{line}");
    assert!(!line.contains('\n'), "one line: {line:?}");
    assert_eq!(table("").unwrap().file_seconds, None);
    assert_eq!(table("").unwrap().file_seconds(), 60);
    assert_eq!(table("file_seconds = 7\n").unwrap().file_seconds(), 7);
    assert!(table("file_seconds = -1\n").is_err());
    assert_eq!(table("file_seconds = 90\n").unwrap().file_seconds, Some(90));
}
