//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface unlisted <list>` over the vendor's published list of keys,
//! one a line: each key it holds that no row names and no guarded entry
//! covers, by its levels, then every row whose key it lacks, a row marked
//! `own` passed over; with `--host`, once where the host is newer than the
//! version homma's guarded list was taken at.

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

/// The line's ending for a key of the list no row names and no entry covers.
const NEW_KEY: &str = " is named by no row and covered by no guarded entry";

/// The line's ending for a row whose key the list lacks.
const LACKED: &str = " is not in the list";

#[test]
fn every_new_key_of_the_list_and_then_every_row_whose_key_it_lacks_is_named() {
    let d = present();
    put(
        d.path(),
        "registry/own.toml",
        "[[surface_key]]\nid = \"own_var\"\nkey = [\"FIXTURE_OWN\"]\nform = \"variable\"\ntext = \
         \"x\"\nown = true\n",
    );
    for m in [0, 1, 5, ROWS.len()] {
        let lines = unlisted(d.path(), m);
        let new: Vec<&str> = lines
            .iter()
            .filter_map(|l| l.strip_suffix(NEW_KEY))
            .collect();
        assert_eq!(
            new.iter().copied().collect::<BTreeSet<&str>>(),
            NEW.iter().copied().collect::<BTreeSet<&str>>(),
            "m = {m}: {lines:?}"
        );
        assert!(
            lines[.. NEW.len()].iter().all(|l| l.ends_with(NEW_KEY)),
            "the new keys come first: {lines:?}"
        );
        let named: BTreeSet<&str> = lines
            .iter()
            .filter_map(|l| l.strip_suffix(LACKED))
            .collect();
        let want: BTreeSet<&str> = ROWS[m ..].iter().copied().collect();
        assert_eq!(named, want, "m = {m}: {lines:?}");
        assert_eq!(
            lines.len(),
            NEW.len() + ROWS.len() - m,
            "m = {m}: {lines:?}"
        );
    }
}

/// `unlisted` over a list of every row key with `args` after it: its exit 0
/// and its lines.
fn unlisted_with(root: &Path, args: &[&str]) -> Vec<String> {
    put(root, "vendor-keys.txt", &(ROWS.join("\n") + "\n"));
    let mut all = vec!["unlisted", "vendor-keys.txt"];
    all.extend(args);
    let out = over(root, &all);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

#[test]
fn a_host_newer_than_the_list_s_version_is_said_once_and_the_same_or_an_older_one_not() {
    let d = present();
    let taken = homma_org::surface_keys::Guarded::shipped().host_version();
    let lines = unlisted_with(d.path(), &["--host", "999999.0.0"]);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains("at host version") && lines[0].contains(taken),
        "{lines:?}"
    );
    assert!(
        !lines[0].contains("999999"),
        "the host's version is not printed: {lines:?}"
    );
    for same_or_older in [taken, "0.0.1"] {
        let lines = unlisted_with(d.path(), &["--host", same_or_older]);
        assert_eq!(lines, Vec::<String>::new(), "--host {same_or_older}");
    }
}

#[test]
fn a_host_version_differing_by_trailing_zero_parts_is_the_same_version() {
    let d = present();
    let taken = homma_org::surface_keys::Guarded::shipped().host_version();
    for same in [format!("{taken}.0"), format!("{taken}.0.0")] {
        let lines = unlisted_with(d.path(), &["--host", &same]);
        assert_eq!(lines, Vec::<String>::new(), "--host {same}");
    }
}

#[test]
fn a_host_version_that_is_no_number_at_its_dots_is_refused_unechoed() {
    let d = present();
    put(d.path(), "vendor-keys.txt", &(ROWS.join("\n") + "\n"));
    for garbage in ["SENTINEL", "2.SENTINEL.1", "2..1", ""] {
        let out = over(d.path(), &[
            "unlisted",
            "vendor-keys.txt",
            "--host",
            garbage,
        ]);
        assert_eq!(
            out.status.code(),
            Some(1),
            "--host {garbage:?}: {}",
            text(&out)
        );
        let said = text(&out);
        assert_eq!(said.lines().count(), 1, "--host {garbage:?}: {said}");
        assert!(!said.contains("SENTINEL"), "{said}");
    }
}

#[test]
fn a_host_version_part_carrying_a_sign_is_no_number_and_is_refused_unechoed() {
    let d = present();
    put(d.path(), "vendor-keys.txt", &(ROWS.join("\n") + "\n"));
    for signed in ["2.+1", "+2.1", "2.1.+0", "2.-1"] {
        let out = over(d.path(), &["unlisted", "vendor-keys.txt", "--host", signed]);
        let said = text(&out);
        assert_eq!(out.status.code(), Some(1), "--host {signed:?}: {said}");
        assert_eq!(said.lines().count(), 1, "--host {signed:?}: {said}");
        assert!(!said.contains(signed), "{said}");
    }
}

#[test]
fn a_key_whose_level_holds_a_dot_is_matched_by_its_joined_spelling() {
    let d = present();
    put(
        d.path(),
        "registry/dotted.toml",
        "[[surface_key]]\nid = \"dotted\"\nkey = [\"dotted.level\"]\nform = \"setting\"\nflag = \
         true\n",
    );
    put(
        d.path(),
        "vendor-keys.txt",
        &(ROWS.join("\n") + "\ndotted.level\n"),
    );
    let out = over(d.path(), &["unlisted", "vendor-keys.txt"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "");
}

#[test]
fn a_list_naming_every_key_prints_nothing() {
    let d = present();
    put(d.path(), "vendor-keys.txt", &(ROWS.join("\n") + "\n"));
    let out = over(d.path(), &["unlisted", "vendor-keys.txt"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "");
}
