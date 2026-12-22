//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `[start] session_field`: the payload's field holding the session's id.

use homma_api::StartConfig;

fn table(text: &str) -> Result<StartConfig, toml::de::Error> {
    toml::from_str(text)
}

// Mutation: a key left out of the table fails the second assertion, since a key it does not know is
// refused; a default field name where the key is unset fails the first.
#[test]
fn a_session_field_is_read_as_written_and_none_where_it_is_unset() {
    assert_eq!(table("").unwrap().session_field, None);
    assert_eq!(
        table("session_field = \"session_id\"\n")
            .unwrap()
            .session_field
            .as_deref(),
        Some("session_id")
    );
    assert!(table("session_field = 3\n").is_err());
}
