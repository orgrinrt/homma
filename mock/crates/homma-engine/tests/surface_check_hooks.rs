//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface check` holds the registration of a hook row to its whole handler, at the user
//! settings and at the project's local file: any field of it taken out, changed or put in by hand is
//! named there, since a rule, a limit or a word that the host is not to wait opens a guard.
#![cfg(unix)]

mod support;

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use support::bin;
use support::seats::{record_path, run_git, seat, text};
use support::surface::{config, edit, over, over_in, present};

/// The session's environment of a start on the fixture's seat, so nothing else misses.
const SESSION: [(&str, &str); 2] = [("FIXTURE_REGION", "north"), ("FIXTURE_TOKEN", "x")];

/// The handler both guards of the fixture are given.
const HANDLER: &str = "handler = { timeout = 5, onFailure = \"block\" }";

/// The lines `check` printed, its exit 0.
fn check(root: &Path) -> Vec<String> {
    let out = over_in(root, &["check"], &SESSION);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

/// The fixture with a guard of the user place and one of the project's, both ruled, bound, written
/// and regenerated.
fn guarded() -> tempfile::TempDir {
    let d = present();
    let root = d.path();
    edit(
        root,
        "homma.toml",
        "run = \"scripts/watch\"",
        &format!(
            "run = \"scripts/watch\"\n{HANDLER}\n\n[[agent.hooks.PreToolUse]]\nmatcher = \
             \"Edit\"\nrun = \"scripts/guard\"\n{HANDLER}"
        ),
    );
    homma_fixture::script(&root.join("scripts/guard"), "#!/bin/sh\nexit 0\n", 0o755);
    run_git(root, &["add", "homma.toml", "scripts/guard"]);
    run_git(root, &["commit", "-q", "-m", "two guards"]);
    let bound = seat(root, None, &["bind"]);
    assert!(bound.status.success(), "{}", text(&bound));
    let written = over(root, &["write"]);
    assert!(written.status.success(), "{}", text(&written));
    let regen = bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["agent", "regen", "--skip-configs", "--skip-surfaces", "--skip-cargo-mock"])
        .env("CLAUDE_CONFIG_DIR", config(root))
        .output()
        .unwrap();
    assert!(regen.status.success(), "{}", text(&regen));
    d
}

/// Each place a guard is registered at: its word and its file.
fn places(root: &Path) -> [(&'static str, PathBuf); 2] {
    [
        ("user_settings", config(root).join("settings.json")),
        ("project_settings", root.join(".claude/settings.local.json")),
    ]
}

/// The group of the guard in `held`, the one of `matcher`.
fn group<'a>(held: &'a mut Value, matcher: &str) -> &'a mut Value {
    held["hooks"]["PreToolUse"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|g| g["matcher"] == matcher)
        .unwrap()
}

/// The matcher of the guard at the place of the word `place`.
fn matcher(place: &str) -> &'static str {
    if place == "user_settings" { "Bash" } else { "Edit" }
}

/// `file` with the handler of the guard under `matcher` changed by `by`.
fn changed(file: &Path, matcher: &str, by: impl FnOnce(&mut serde_json::Map<String, Value>)) {
    let mut held: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    by(group(&mut held, matcher)["hooks"][0]
        .as_object_mut()
        .unwrap());
    std::fs::write(file, serde_json::to_string_pretty(&held).unwrap()).unwrap();
}

/// Each way a field of a handler is changed by hand: the field, and its value, none for one taken
/// out.
fn ways() -> Vec<(&'static str, Option<Value>)> {
    vec![
        ("timeout", None),
        ("timeout", Some(json!(600))),
        ("onFailure", None),
        ("onFailure", Some(json!("continue"))),
        ("async", Some(json!(true))),
        ("asyncRewake", Some(json!(true))),
        ("if", Some(json!("Bash(true *)"))),
        ("type", Some(json!("prompt"))),
    ]
}

// Mutation that fails it: the registration held by its event, matcher and command alone, one place
// left out, or only the fields the row gives compared.
#[test]
fn a_field_of_a_registration_s_handler_changed_by_hand_is_named_at_its_place() {
    let d = guarded();
    assert_eq!(check(d.path()), Vec::<String>::new(), "as written");
    for (place, file) in places(d.path()) {
        let bytes = std::fs::read(&file).unwrap();
        for (field, value) in ways() {
            changed(&file, matcher(place), |handler| {
                match &value {
                    Some(v) => handler.insert(field.to_string(), v.clone()),
                    None => handler.remove(field),
                };
            });
            assert_eq!(
                check(d.path()),
                [format!("hooks {place} differs")],
                "{field} {value:?} at {place}"
            );
            std::fs::write(&file, &bytes).unwrap();
        }
    }
}

// Mutation that fails it: a registration that is not there named as one that differs, or not at all.
#[test]
fn a_registration_taken_out_by_hand_is_missing_at_its_place() {
    let d = guarded();
    for (place, file) in places(d.path()) {
        let bytes = std::fs::read(&file).unwrap();
        let mut held: Value = serde_json::from_slice(&bytes).unwrap();
        group(&mut held, matcher(place))["hooks"] = json!([]);
        std::fs::write(&file, serde_json::to_string_pretty(&held).unwrap()).unwrap();
        assert_eq!(check(d.path()), [format!("hooks {place} missing")]);
        std::fs::write(&file, &bytes).unwrap();
    }
}

// Mutation that fails it: a second handler of the same command read past, since the first one
// matches.
#[test]
fn a_registration_beside_one_of_the_same_command_that_differs_is_named() {
    let d = guarded();
    for (place, file) in places(d.path()) {
        let bytes = std::fs::read(&file).unwrap();
        let mut held: Value = serde_json::from_slice(&bytes).unwrap();
        let handlers = group(&mut held, matcher(place))["hooks"]
            .as_array_mut()
            .unwrap();
        let mut second = handlers[0].clone();
        second.as_object_mut().unwrap().remove("onFailure");
        handlers.push(second);
        std::fs::write(&file, serde_json::to_string_pretty(&held).unwrap()).unwrap();
        assert_eq!(check(d.path()), [format!("hooks {place} differs")]);
        std::fs::write(&file, &bytes).unwrap();
    }
}

// Mutation that fails it: the project's registrations compared only where a seat is bound.
#[test]
fn the_project_s_registrations_are_compared_with_no_seat_bound() {
    let d = guarded();
    std::fs::remove_file(record_path(d.path())).unwrap();
    let before = check(d.path());
    assert!(
        before.iter().all(|l| !l.starts_with("hooks ")),
        "{before:?}"
    );
    for (place, file) in places(d.path()) {
        changed(&file, matcher(place), |h| {
            h.remove("onFailure");
        });
    }
    let after = check(d.path());
    let named: Vec<&String> = after.iter().filter(|l| l.starts_with("hooks ")).collect();
    // The user settings are a seat's, and none is bound.
    assert_eq!(named, ["hooks project_settings differs"]);
}

/// `local` holding text that is no JSON, a word of which no line may repeat.
fn spoiled(local: &Path) {
    std::fs::write(local, "{\n  \"hooks\": SENTINEL\n}\n").unwrap();
}

/// Holds what `out` said to the place of the spoiled file and none of its text.
fn names_the_place(out: &std::process::Output, case: &str) {
    let said = text(out);
    assert_eq!(
        said.matches("settings.local.json:2:").count(),
        1,
        "{case}: {said}"
    );
    assert!(!said.contains("SENTINEL"), "{case}: {said}");
}

// Mutation that fails it: a local file that does not parse passed over as one with no registration,
// or, with no seat, handed up as an error, which ends the check before its other lines.
#[test]
fn a_local_file_that_does_not_parse_is_named_by_its_place_with_and_without_a_seat() {
    let d = guarded();
    let [_, (_, local)] = places(d.path());
    std::fs::remove_file(record_path(d.path())).unwrap();
    // A session that lacks a value whose row says to report it, so the check has a line of its own.
    let lacks = &SESSION[1 ..];
    let missing = "FIXTURE_REGION env_dialog missing";
    let before = over_in(d.path(), &["check"], lacks);
    assert_eq!(before.status.code(), Some(0), "{}", text(&before));
    assert!(text(&before).contains(missing), "{}", text(&before));
    let bytes = std::fs::read(&local).unwrap();
    spoiled(&local);
    let out = over_in(d.path(), &["check"], lacks);
    names_the_place(&out, "no seat");
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains(missing), "{}", text(&out));

    std::fs::write(&local, bytes).unwrap();
    let bound = seat(d.path(), None, &["bind"]);
    assert!(bound.status.success(), "{}", text(&bound));
    spoiled(&local);
    let out = over_in(d.path(), &["check"], &SESSION);
    names_the_place(&out, "a seat");
    assert_eq!(out.status.code(), Some(2), "{}", text(&out));
}

/// `local` with its hooks changed by `by`.
fn hooks(local: &Path, by: impl FnOnce(&mut Value)) {
    let mut held: Value = serde_json::from_slice(&std::fs::read(local).unwrap()).unwrap();
    by(&mut held["hooks"]);
    std::fs::write(local, serde_json::to_string_pretty(&held).unwrap()).unwrap();
}

// Mutation that fails it: the registrations compared from the wrappers alone, so one no wrapper gives is
// compared with nothing.
#[test]
fn a_registration_of_homma_s_that_no_wrapper_gives_is_stale_with_and_without_a_seat() {
    let d = guarded();
    let [_, (_, local)] = places(d.path());
    let wrapper = d
        .path()
        .join(".claude/hooks/_declared--PreToolUse--scripts_guard.sh");
    let bytes = std::fs::read(&local).unwrap();
    let written = std::fs::read(&wrapper).unwrap();
    let stale = "hooks project_settings stale";
    let of_the_hooks = |root: &Path| -> Vec<String> {
        check(root)
            .into_iter()
            .filter(|l| l.starts_with("hooks "))
            .collect()
    };
    for bound in [true, false] {
        if !bound {
            std::fs::remove_file(record_path(d.path())).unwrap();
        }
        std::fs::remove_file(&wrapper).unwrap();
        assert_eq!(of_the_hooks(d.path()), [stale], "gone, {bound}");
        homma_fixture::script(&wrapper, std::str::from_utf8(&written).unwrap(), 0o755);
        assert_eq!(
            of_the_hooks(d.path()),
            Vec::<String>::new(),
            "back, {bound}"
        );

        hooks(&local, |hooks| {
            hooks["PostToolUse"] = hooks["PreToolUse"].clone();
        });
        assert_eq!(of_the_hooks(d.path()), [stale], "a second event, {bound}");
        std::fs::write(&local, &bytes).unwrap();

        // The one it carries is not there, and the one that stands it does not carry.
        hooks(&local, |hooks| {
            hooks["PreToolUse"][0]["matcher"] = json!("Bash");
        });
        let named = of_the_hooks(d.path());
        assert!(
            named.len() == 2 && named.iter().any(|l| l == stale),
            "{named:?}"
        );
        std::fs::write(&local, &bytes).unwrap();
    }
}

// Mutation that fails it: every registration no wrapper gives named, a person's own among them.
#[test]
fn a_registration_that_is_not_homma_s_is_not_named() {
    let d = guarded();
    let [_, (_, local)] = places(d.path());
    let own = d.path().join(".claude/hooks/mine--own.sh");
    homma_fixture::script(&own, "#!/bin/sh\nexit 0\n", 0o755);
    hooks(&local, |hooks| {
        for command in [
            "/bin/true",
            "\"${CLAUDE_PROJECT_DIR}\"/.claude/hooks/mine--own.sh",
            "\"${CLAUDE_PROJECT_DIR}\"/.claude/hooks/gone.sh",
        ] {
            hooks["PreToolUse"].as_array_mut().unwrap().push(json!({
                "matcher": "Edit",
                "hooks": [{ "type": "command", "command": command }],
            }));
        }
    });
    assert_eq!(check(d.path()), Vec::<String>::new());
}

// Mutation that fails it: any path with the hooks' directory in it taken for one of this clone's, so a hook of
// the person's own home whose name has the form of homma's is named, and the regen takes it away.
#[test]
fn a_hook_of_another_directory_is_a_person_s_whatever_its_name_is() {
    let d = guarded();
    let [_, (_, local)] = places(d.path());
    let home = tempfile::tempdir().unwrap();
    let own = home.path().join(".claude/hooks/notify--done.sh");
    homma_fixture::script(&own, "#!/bin/sh\nexit 0\n", 0o755);
    let theirs = [
        own.display().to_string(),
        "~/.claude/hooks/notify--done.sh".to_string(),
        "\"$HOME\"/.claude/hooks/notify--done.sh --quiet".to_string(),
    ];
    let ours = d.path().join(".claude/hooks/acre--gone.sh");
    let gone = [
        ours.display().to_string(),
        "\"$CLAUDE_PROJECT_DIR\"/.claude/hooks/acre--gone.sh".to_string(),
        "bash .claude/hooks/acre--gone.sh".to_string(),
        "./.claude/hooks/acre--gone.sh".to_string(),
    ];
    let bytes = std::fs::read(&local).unwrap();
    let with = |commands: &[String]| {
        std::fs::write(&local, &bytes).unwrap();
        hooks(&local, |hooks| {
            for command in commands {
                hooks["PreToolUse"].as_array_mut().unwrap().push(json!({
                    "matcher": "Edit",
                    "hooks": [{ "type": "command", "command": command }],
                }));
            }
        });
    };
    with(&theirs);
    assert_eq!(check(d.path()), Vec::<String>::new());
    for one in gone.clone() {
        with(&[one.clone()]);
        assert_eq!(check(d.path()), ["hooks project_settings stale"], "{one}");
    }
    // The regen takes away what the check names and leaves the person's.
    with(&[theirs.as_slice(), gone.as_slice()].concat());
    let regen = bin()
        .arg("--config")
        .arg(d.path().join("homma.toml"))
        .args(["agent", "regen", "--skip-configs", "--skip-surfaces", "--skip-cargo-mock"])
        .env("CLAUDE_CONFIG_DIR", config(d.path()))
        .output()
        .unwrap();
    assert!(regen.status.success(), "{}", text(&regen));
    let held = std::fs::read_to_string(&local).unwrap();
    assert_eq!(held.matches("notify--done.sh").count(), 3, "{held}");
    assert!(!held.contains("acre--gone.sh"), "{held}");
}
