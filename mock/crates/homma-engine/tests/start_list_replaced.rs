//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The record's list of the drifts and misses part 3 named is replaced at every start, a refused one
//! among them: a start refused at the config, the payload or the bind ran no part 3, so it leaves no
//! list of the start before it. Every start here runs over a fixture in a temporary directory.

mod support;

use std::path::Path;

use support::seats::put;
use support::start::{TABLE, record, run, said};
use support::steps::{step, wait, with_steps};

/// The variable the fixture's region row names, and a value of it that drifts from the row's.
const REGION: (&str, &str) = ("FIXTURE_REGION", "south");

/// The record's list of what the latest start's part 3 named.
fn list(root: &Path) -> Vec<String> {
    record(root)
        .and_then(|r| r.get("named").and_then(|n| n.as_array().cloned()))
        .map(|n| {
            n.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// A fixture started in a drifted region, whose record's list holds the drift.
fn drifted() -> tempfile::TempDir {
    let d = with_steps(TABLE, &[step("a", &["true"], "")], &[]);
    let out = run(d.path(), &[], "{\"source\":\"startup\"}", &[REGION]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert!(
        list(d.path())
            .iter()
            .any(|k| k.starts_with("drift:FIXTURE_REGION")),
        "the drift is listed: {:?}",
        list(d.path())
    );
    d
}

// Mutation: a refusal that writes its place and leaves the list as it stood, which keeps the earlier
// start's drift at the config and at the payload; at the bind, which comes after a start that binds
// has begun the record afresh, that and an afresh that keeps the list together keep it.
/// A start refused: where it is refused, and the run that meets it.
type RefusedRun<'a> = (&'a str, &'a dyn Fn(&Path) -> std::process::Output);

#[test]
fn list_replaced_by_a_start_refused_at_the_config_the_payload_or_the_bind() {
    let config = |root: &Path| {
        put(root, "homma.local.toml", "[session\n");
        run(root, &[], "{\"source\":\"resume\"}", &[REGION])
    };
    let payload = |root: &Path| run(root, &[], "[1]", &[REGION]);
    let bind = |root: &Path| {
        let file = root.join("registry/classes.toml");
        let mut rows = std::fs::read_to_string(&file).unwrap();
        rows.push_str("\n# an edit not committed\n");
        std::fs::write(file, rows).unwrap();
        run(root, &[], "{\"source\":\"startup\"}", &[REGION])
    };
    let cases: [RefusedRun<'_>; 3] = [("config", &config), ("payload", &payload), ("bind", &bind)];
    for (place, refuse) in cases {
        let d = drifted();
        let out = refuse(d.path());
        assert_eq!(out.status.code(), Some(1), "{place}: {}", said(&out));
        let refused = record(d.path()).and_then(|r| {
            r.get("refused")
                .and_then(|v| v.as_str().map(str::to_string))
        });
        assert_eq!(refused.as_deref(), Some(place), "{place}");
        assert_eq!(
            list(d.path()),
            Vec::<String>::new(),
            "{place}: no earlier list"
        );
    }
}
