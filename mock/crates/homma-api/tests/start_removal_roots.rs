//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `[start] removal_roots`: the directories a removal may reach.

use homma_api::StartConfig;

fn table(text: &str) -> Result<StartConfig, toml::de::Error> {
    toml::from_str(text)
}

// Mutation: a key left out of the table fails the parse of the second assertion, which the table
// refuses as an unknown key; a key read with a default other than none fails the first.
#[test]
fn the_removal_roots_are_read_as_written_and_none_where_unset() {
    assert_eq!(table("").unwrap().removal_roots, None);
    assert_eq!(
        table("removal_roots = [\"~/cache\", \"/var/tmp/seat\"]\n")
            .unwrap()
            .removal_roots,
        Some(vec!["~/cache".to_string(), "/var/tmp/seat".to_string()])
    );
    assert_eq!(
        table("removal_roots = []\n").unwrap().removal_roots,
        Some(Vec::new())
    );
    assert!(table("removal_roots = \"~/cache\"\n").is_err());
}
