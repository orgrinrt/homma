//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface unlisted <list>` over the vendor's published list of keys,
//! one a line: the keys it holds that no row names and no guarded entry
//! covers, then every row whose key it lacks, a row marked `own` passed over.

mod support;

use std::collections::BTreeSet;
use std::path::Path;

use support::seats::{put, text};
use support::surface::{over, present};

/// Every key the fixture's rows name, as the list spells it.
const ROWS: [&str; 13] = [
    "fixtureModel",
    "tidyAfterDays",
    "signCommits",
    "FIXTURE_MAX_OUTPUT",
    "staleNote",
    "view.pane",
    "FIXTURE_REGION",
    "FIXTURE_TOKEN",
    "greeting",
    "effort",
    "voice.tone",
    "FIXTURE_TURNS",
    "shownTools",
];

/// Keys of the vendor's list no row names and no guarded entry covers.
const NEW: [&str; 4] = ["newKeyA", "newKeyB", "NEW_FIXTURE_VAR", "nested.newKey"];

/// Keys of the vendor's list a guarded entry covers.
const GUARDED: [&str; 2] = ["permissions.allow", "hooks"];

/// `unlisted` over a list of the first `m` row keys, the guarded keys and
/// the new keys: its exit 0 and its lines.
fn unlisted(root: &Path, m: usize) -> Vec<String> {
    let mut list: Vec<&str> = ROWS[.. m].to_vec();
    list.extend(GUARDED);
    list.extend(NEW);
    put(root, "vendor-keys.txt", &(list.join("\n") + "\n"));
    let out = over(root, &["unlisted", "vendor-keys.txt"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

#[test]
fn every_row_whose_key_the_list_lacks_is_named_and_the_new_keys_are_counted() {
    let d = present();
    put(
        d.path(),
        "registry/own.toml",
        "[[surface_key]]\nid = \"own_var\"\nkey = [\"FIXTURE_OWN\"]\nform = \"variable\"\ntext = \
         \"x\"\nown = true\n",
    );
    for m in [0, 1, 5, ROWS.len()] {
        let lines = unlisted(d.path(), m);
        let named: BTreeSet<&str> = lines
            .iter()
            .filter_map(|l| l.strip_suffix(" is not in the list"))
            .collect();
        let want: BTreeSet<&str> = ROWS[m ..].iter().copied().collect();
        assert_eq!(named, want, "m = {m}: {lines:?}");
        assert_eq!(
            lines
                .iter()
                .filter(|l| l.starts_with(&format!("{} keys of the list", NEW.len())))
                .count(),
            1,
            "m = {m}: {lines:?}"
        );
        assert_eq!(lines.len(), 1 + ROWS.len() - m, "m = {m}: {lines:?}");
    }
}

#[test]
fn a_list_naming_every_key_prints_nothing() {
    let d = present();
    put(d.path(), "vendor-keys.txt", &(ROWS.join("\n") + "\n"));
    let out = over(d.path(), &["unlisted", "vendor-keys.txt"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "");
}
