//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A drift as a kind of failure: handed on once by `drift:`, its row's id and its place, taken out
//! of the file of ids handed when it goes, stopping the start at a place a person writes where its
//! row says `stop`, and listed in the record by its kind at every start.

mod support;

use std::path::Path;

use support::handing::{TAKES, bare, filed, took_ids};
use support::seats::{put, run_git, text};
use support::start::{PROMPT_TABLE, flag, prompt_with, record, run, said, without_a_role};
use support::steps::{held, marks, with_steps};
use support::surface::put_value;

/// A row of a variable given by hand in the cloud environment's dialog, with a value of its own and
/// `miss = stop`.
const ZONE: &str = "[[surface_key]]\nid = \"zone\"\nkey = [\"FIXTURE_ZONE\"]\nform = \"variable\"\ntext = \
                    \"inner\"\nby_hand = [\"env_dialog\"]\nmiss = \"stop\"\n";

/// A produced row, which a `put` gives both places.
const THRESHOLD: &str = "[[surface_key]]\nid = \"threshold\"\nkey = [\"FIXTURE_THRESHOLD\"]\nform = \
                         \"variable\"\nproduced = true\nmiss = \"report\"\n";

/// `rows` committed as a file of the registry.
fn rows(root: &Path, file: &str, rows: &str) {
    put(root, &format!("registry/{file}"), rows);
    run_git(root, &["add", "."]);
    run_git(root, &["commit", "-q", "-m", file]);
}

/// A start of `source` in a session whose region is `region`, its zone `inner` unless it is given.
fn go(root: &Path, source: &str, vars: &[(&str, &str)]) -> std::process::Output {
    let mut all = vec![("FIXTURE_REGION", "north")];
    all.extend_from_slice(vars);
    run(root, &[], &format!("{{\"source\":\"{source}\"}}"), &all)
}

/// The kinds the record of the latest start lists.
fn named(root: &Path) -> Vec<String> {
    record(root)
        .and_then(|r| r.get("named").cloned())
        .and_then(|v| v.as_array().cloned())
        .map(|l| l.iter().map(|v| v.as_str().unwrap().to_string()).collect())
        .unwrap_or_default()
}

#[test]
fn a_drift_of_a_report_row_in_the_session_is_printed_and_handed_as_a_drift_kind() {
    // Mutation: the drifts left out of what the start's part 4 sees, so nothing is handed.
    let d = bare("", TAKES);
    let out = go(d.path(), "startup", &[("FIXTURE_REGION", "south")]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(
        text(&out)
            .lines()
            .any(|l| l == "FIXTURE_REGION env_dialog differs"),
        "{}",
        said(&out)
    );
    assert_eq!(took_ids(d.path()), ["drift:FIXTURE_REGION:env_dialog"]);
    assert_eq!(filed(d.path()), ["drift:FIXTURE_REGION:env_dialog"]);
}

#[test]
fn a_drift_is_handed_once_and_when_mended_is_taken_out_and_handed_again_when_it_returns() {
    // Mutation: a drift kind no longer taken out of the file of ids when it is not found, so the
    // fourth start hands nothing and the third leaves the file as it was.
    let d = bare("", TAKES);
    let drifted = [("FIXTURE_REGION", "south")];
    assert_eq!(go(d.path(), "startup", &drifted).status.code(), Some(0));
    assert_eq!(go(d.path(), "resume", &drifted).status.code(), Some(0));
    assert_eq!(took_ids(d.path()).len(), 1, "{:?}", took_ids(d.path()));
    assert_eq!(go(d.path(), "resume", &[]).status.code(), Some(0));
    assert!(filed(d.path()).is_empty(), "{:?}", filed(d.path()));
    assert_eq!(go(d.path(), "resume", &drifted).status.code(), Some(0));
    assert_eq!(took_ids(d.path()), [
        "drift:FIXTURE_REGION:env_dialog",
        "drift:FIXTURE_REGION:env_dialog"
    ]);
}

#[test]
fn a_drift_of_a_stop_row_in_the_session_stops_the_start_with_exit_2_and_its_line() {
    // Mutation: a drift never stopping the start, so the exit is 0 and the record holds no stop.
    let d = bare("", TAKES);
    rows(d.path(), "zone.toml", ZONE);
    let out = go(d.path(), "startup", &[("FIXTURE_ZONE", "inner")]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let out = go(d.path(), "resume", &[("FIXTURE_ZONE", "outer")]);
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    assert_eq!(
        text(&out)
            .lines()
            .filter(|l| l.contains("FIXTURE_ZONE"))
            .collect::<Vec<_>>(),
        ["FIXTURE_ZONE env_dialog differs"]
    );
    let stopped = record(d.path()).unwrap()["stopped"]["line"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(stopped, "FIXTURE_ZONE env_dialog differs");
    assert!(
        took_ids(d.path()).is_empty(),
        "a start the surface stopped hands nothing, as a stopping miss does"
    );
}

#[test]
fn a_drift_of_a_stop_row_refuses_a_prompt_that_binds() {
    // Mutation: the drift's stop not read by the check a prompt runs, so the prompt exits 0 and
    // is accepted.
    let d = with_steps(
        PROMPT_TABLE,
        &[marks("a", ""), marks("b", "prompt = true")],
        &[],
    );
    without_a_role(d.path());
    rows(d.path(), "zone.toml", ZONE);
    let out = go(d.path(), "startup", &[("FIXTURE_ZONE", "inner")]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let out = prompt_with(d.path(), "role: builder", &[("FIXTURE_ZONE", "outer")]);
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    assert!(
        text(&out)
            .lines()
            .any(|l| l == "FIXTURE_ZONE env_dialog differs"),
        "{}",
        said(&out)
    );
    assert!(!flag(d.path(), "accepted"), "the prompt is refused");
}

#[test]
fn a_drift_in_the_shared_file_follows_its_rows_miss_rule_and_is_handed_on() {
    // Mutation: the shared file's drift not handed on, or one of a `stop` row not stopping.
    let d = bare("", TAKES);
    rows(d.path(), "zone.toml", ZONE);
    let shared = d.path().join(".claude/settings.json");
    std::fs::create_dir_all(shared.parent().unwrap()).unwrap();
    std::fs::write(&shared, r#"{ "greeting": "x" }"#).unwrap();
    let zone = [("FIXTURE_ZONE", "inner")];
    let out = go(d.path(), "startup", &zone);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(took_ids(d.path()), ["drift:greeting:shared_settings"]);
    std::fs::write(&shared, r#"{ "env": { "FIXTURE_ZONE": "x" } }"#).unwrap();
    let out = go(d.path(), "resume", &zone);
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    assert!(
        text(&out)
            .lines()
            .any(|l| l.starts_with("FIXTURE_ZONE") && l.contains("shared")),
        "{}",
        said(&out)
    );
}

#[test]
fn a_drift_at_a_place_the_generator_writes_is_handed_on_and_holds_nothing() {
    // Mutation: a drift at a place the generator writes stopping the start, or not handed.
    let d = bare("", TAKES);
    rows(d.path(), "produced.toml", THRESHOLD);
    assert_eq!(go(d.path(), "startup", &[]).status.code(), Some(0));
    let out = put_value(d.path(), "threshold", "4321");
    assert!(out.status.success(), "{}", text(&out));
    let local = d.path().join(".claude/settings.local.json");
    let mut held: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&local).unwrap()).unwrap();
    held["env"]
        .as_object_mut()
        .unwrap()
        .remove("FIXTURE_THRESHOLD");
    std::fs::write(&local, serde_json::to_vec_pretty(&held).unwrap()).unwrap();
    let out = go(d.path(), "resume", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(took_ids(d.path()), [
        "drift:FIXTURE_THRESHOLD:project_settings"
    ]);
}

#[test]
fn the_record_lists_each_drift_and_miss_of_the_latest_start_by_kind_each_start_replacing_it() {
    // Mutation: the list added to and not replaced, or not written by a start that keeps the
    // binding, so the second or the third check below names an older entry.
    let d = bare("", TAKES);
    let out = run(d.path(), &[], "{\"source\":\"startup\"}", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(
        named(d.path()),
        ["FIXTURE_REGION"],
        "a miss is listed by its id"
    );
    let out = go(d.path(), "resume", &[("FIXTURE_REGION", "south")]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(named(d.path()), ["drift:FIXTURE_REGION:env_dialog"]);
    let out = go(d.path(), "resume", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(named(d.path()).is_empty(), "{:?}", named(d.path()));
}

// Mutation that fails it: what the check could not read with no seat handed up as an error, so the
// start stops and every call is held; or passed over, so the start says nothing of the file.
#[test]
fn a_start_with_no_seat_goes_on_over_a_local_file_that_does_not_parse_and_holds_no_call() {
    let d = bare("", TAKES);
    without_a_role(d.path());
    rows(d.path(), "zone.toml", ZONE);
    let local = d.path().join(".claude/settings.local.json");
    std::fs::create_dir_all(local.parent().unwrap()).unwrap();
    std::fs::write(&local, "{ \"hooks\": SENTINEL").unwrap();
    let inner = [("FIXTURE_ZONE", "inner")];
    for source in ["startup", "resume", "clear"] {
        let out = go(d.path(), source, &inner);
        assert_eq!(out.status.code(), Some(0), "{source}: {}", said(&out));
        assert!(
            said(&out).contains("settings.local.json:1:") && !said(&out).contains("SENTINEL"),
            "{source}: {}",
            said(&out)
        );
        let calls = held(d.path());
        assert_eq!(calls.status.code(), Some(0), "{source}: {}", said(&calls));
    }
    assert_eq!(
        std::fs::read_to_string(&local).unwrap(),
        "{ \"hooks\": SENTINEL",
        "the file is left as it is"
    );

    // What stops a start stops this one: a value the session lacks and its row stops for.
    let out = go(d.path(), "startup", &[]);
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    assert!(
        said(&out).contains("settings.local.json:1:") && said(&out).contains("FIXTURE_ZONE"),
        "{}",
        said(&out)
    );
    assert_eq!(held(d.path()).status.code(), Some(2));
}

// Mutation that fails it: a check that could not read the registrations taken for one that read no row, so a
// miss that is mended is not taken out and is not handed again when it comes back; or for one that read all,
// so a drift of the registrations passes with nothing compared.
#[test]
fn a_miss_mended_under_a_local_file_that_does_not_parse_has_passed_and_the_registrations_have_not()
{
    let d = bare("", TAKES);
    without_a_role(d.path());
    let start = |region: bool| {
        let vars: &[(&str, &str)] = if region { &[("FIXTURE_REGION", "north")] } else { &[] };
        let out = run(d.path(), &[], "{\"source\":\"resume\"}", vars);
        assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    };
    let local = d.path().join(".claude/settings.local.json");
    std::fs::create_dir_all(local.parent().unwrap()).unwrap();
    let stands = r#"{"hooks":{"PreToolUse":[{"hooks":[{"type":"command","command":"\"${CLAUDE_PROJECT_DIR}\"/.claude/hooks/x--gone.sh"}]}]}}"#;
    let (miss, drift) = ("FIXTURE_REGION", "drift:hooks:project_settings");
    std::fs::write(&local, stands).unwrap();
    start(false);
    let mut held = filed(d.path());
    held.sort();
    assert_eq!(held, [miss, drift]);

    std::fs::write(&local, "{ \"hooks\": SENTINEL").unwrap();
    start(true);
    assert_eq!(filed(d.path()), [drift], "the miss has passed");
    start(false);
    let handed = took_ids(d.path());
    assert_eq!(
        handed.iter().filter(|id| *id == miss).count(),
        2,
        "{handed:?}"
    );

    std::fs::write(&local, "{}").unwrap();
    start(true);
    assert!(filed(d.path()).is_empty(), "{:?}", filed(d.path()));
}

// Mutation that fails it: every drift but that of the registrations passed by a check with no seat and a local
// file that does not read, which compared none of a seat's keys.
#[test]
fn a_drift_of_a_seat_s_key_stands_where_no_seat_is_bound_and_the_local_file_does_not_parse() {
    let d = bare("", TAKES);
    rows(d.path(), "produced.toml", THRESHOLD);
    assert_eq!(go(d.path(), "startup", &[]).status.code(), Some(0));
    let out = put_value(d.path(), "threshold", "4321");
    assert!(out.status.success(), "{}", text(&out));
    let local = d.path().join(".claude/settings.local.json");
    let mut held: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&local).unwrap()).unwrap();
    held["env"]
        .as_object_mut()
        .unwrap()
        .remove("FIXTURE_THRESHOLD");
    std::fs::write(&local, serde_json::to_vec_pretty(&held).unwrap()).unwrap();
    assert_eq!(go(d.path(), "resume", &[]).status.code(), Some(0));
    let drift = "drift:FIXTURE_THRESHOLD:project_settings";
    assert_eq!(filed(d.path()), [drift]);
    without_a_role(d.path());
    std::fs::write(&local, "{ \"hooks\": SENTINEL").unwrap();
    let out = go(d.path(), "startup", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(filed(d.path()), [drift]);
}
