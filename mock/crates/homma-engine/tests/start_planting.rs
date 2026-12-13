//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start rehearse --plant`: a drift and a missing key of each miss rule planted in the
//! rehearsal's own memory over the live rows, each of which the surface check must name. Every
//! rehearsal here runs over a fixture committed in a temporary directory, with a home of its own.

#![cfg(target_os = "linux")]

mod support;

use std::path::Path;

use support::seats::{run_git, text};
use support::start::{TABLE, record_path, run, said, without_a_role};
use support::steps::{step, wait, with_steps};
use support::surface::edit;

/// The keys that name the session's field in the payload and its variable in the environment.
const KEYS: &str = "session_field = \"session_id\"\nsession_variable = \"FIXTURE_SESSION\"\n";

/// A fixture whose start passed in the session `s-1`.
fn started(rows: Option<(&str, &str)>) -> tempfile::TempDir {
    let d = with_steps(&format!("{TABLE}{KEYS}"), &[step("a", &["true"], "")], &[]);
    if let Some((from, to)) = rows {
        edit(d.path(), "registry/overlay.toml", from, to);
        run_git(d.path(), &["commit", "-qam", "the rows changed"]);
    }
    let payload = "{\"source\":\"startup\",\"session_id\":\"s-1\"}";
    let out = run(d.path(), &[], payload, &[("FIXTURE_REGION", "north")]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    d
}

/// `homma start rehearse --plant` in the environment of the session `s-1`.
fn plant(root: &Path) -> std::process::Output {
    run(root, &["rehearse", "--plant"], "", &[
        ("FIXTURE_SESSION", "s-1"),
        ("FIXTURE_REGION", "north"),
    ])
}

#[test]
fn planted_faults_of_each_rule_are_each_named_and_the_rehearsal_exits_0() {
    // Mutation: the check run over the unchanged environment, which names none of the three; a
    // missing key taken out of the wrong variable; or a planted fault counted as a fault, which
    // exits 1.
    let d = started(None);
    let out = plant(d.path());
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let shown = text(&out);
    for rule in ["drift:", "stop:", "report:"] {
        let named = shown
            .lines()
            .filter(|l| l.starts_with(&format!("planted and named: `{rule}")))
            .count();
        assert_eq!(named, 1, "{rule}: {}", said(&out));
    }
}

#[test]
fn planted_over_rows_with_no_report_row_says_so_once_and_plants_nothing_for_it() {
    // Mutation: the rule said at every row, or not said, or a report fault planted over a row of
    // another rule.
    let d = started(Some(("miss = \"report\"", "miss = \"stop\"")));
    let out = plant(d.path());
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let shown = text(&out);
    let said_once = shown
        .lines()
        .filter(|l| l.contains("no row takes the rule `report`"))
        .count();
    assert_eq!(said_once, 1, "{}", said(&out));
    assert!(
        !shown.contains("planted and named: `report:"),
        "{}",
        said(&out)
    );
}

#[test]
fn planted_over_variable_rows_the_check_cannot_name_at_a_place_says_the_drift_once() {
    // Mutation: a drift planted over a row the check names at no place, which the check then does
    // not name and the rehearsal exits 1 for; or the rule said at every row, or not said.
    let d = with_steps(&format!("{TABLE}{KEYS}"), &[step("a", &["true"], "")], &[]);
    without_a_role(d.path());
    let payload = "{\"source\":\"startup\",\"session_id\":\"s-1\"}";
    let out = run(d.path(), &[], payload, &[("FIXTURE_REGION", "north")]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    let out = plant(d.path());
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let shown = text(&out);
    let said_once = shown
        .lines()
        .filter(|l| l.contains("no row takes the rule `drift`"))
        .count();
    assert_eq!(said_once, 1, "{}", said(&out));
    assert!(
        !shown.contains("planted and named: `drift:"),
        "{}",
        said(&out)
    );
    assert!(
        !shown.contains("was not named by the surface check"),
        "no fault is named of it: {}",
        said(&out)
    );
}

#[test]
fn planted_faults_leave_the_rows_the_history_and_the_real_environment_as_they_were() {
    // Mutation: a fault planted by writing the settings or the process's environment, which a
    // plain rehearsal after the planted one then names.
    let d = started(None);
    // The record, its list of part 3 among it, and every commit as they stood before the plant.
    let record = std::fs::read(record_path(d.path())).unwrap();
    let commits = run_git(d.path(), &["rev-list", "--all"]);
    assert_eq!(plant(d.path()).status.code(), Some(0));
    assert_eq!(
        std::fs::read(record_path(d.path())).unwrap(),
        record,
        "a plant leaves the record and its list as they were"
    );
    assert_eq!(
        run_git(d.path(), &["rev-list", "--all"]),
        commits,
        "a plant leaves the commits as they were"
    );
    let plain = run(d.path(), &["rehearse"], "", &[
        ("FIXTURE_SESSION", "s-1"),
        ("FIXTURE_REGION", "north"),
    ]);
    assert_eq!(plain.status.code(), Some(0), "{}", said(&plain));
    // Nothing but the third area's lines of the steps that passed.
    for line in text(&plain).lines() {
        assert!(
            line.starts_with("the step `") && line.contains("` passed: "),
            "{}",
            said(&plain)
        );
    }
}
