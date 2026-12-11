//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start`: the host's version, the first line of what `[start] host_version` names prints,
//! handed to the check of the vendor's keys, and said once as none where the key is unset.

mod support;

use support::seats::text;
use support::start::{TABLE, at, content, program, said};

/// The sentence a host newer than the guarded list's version is said with.
const NEWER: &str = "the host is newer than homma's guarded list";

/// The fixture with a program `scripts/host-version` printing `printed`, named by the table.
fn with_host(printed: &str) -> tempfile::TempDir {
    let table = format!("{TABLE}host_version = [\"scripts/host-version\"]\n");
    let d = content(&table, "");
    program(
        d.path(),
        "scripts/host-version",
        &format!("printf '%s' '{printed}'"),
    );
    d
}

#[test]
fn a_host_newer_than_the_guarded_list_is_said_from_the_first_line_the_program_prints() {
    let d = with_host("999.0.0\n1.0.0");
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let said = text(&out);
    assert_eq!(said.matches(NEWER).count(), 1, "said once: {said}");
}

#[test]
fn only_the_first_line_is_handed() {
    let d = with_host("0.0.1\n999.0.0");
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(!text(&out).contains(NEWER), "{}", said(&out));
}

#[test]
fn a_host_that_is_not_newer_says_nothing_of_it() {
    let d = with_host("0.0.1");
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(!text(&out).contains(NEWER), "{}", said(&out));
    assert!(!text(&out).contains("host_version"), "{}", said(&out));
}

#[test]
fn with_the_key_unset_no_version_is_handed_and_it_says_so_once() {
    let d = content(TABLE, "");
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let said = text(&out);
    let lines: Vec<&str> = said
        .lines()
        .filter(|l| l.contains("host_version"))
        .collect();
    assert_eq!(lines.len(), 1, "once: {said}");
    assert!(!said.contains(NEWER), "{said}");
}
