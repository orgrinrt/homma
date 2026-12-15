//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The read of a member's own registrations: each hook a member's
//! `.claude/settings.json` runs under `.claude/hooks/`, by its name, with every
//! event, matcher, program and argument list it is run with, and the matchers a
//! hook's own body names where nothing registers it. It is this crate's, as the
//! read of the wrappers homma wrote is, and the engine writes the wrappers from
//! it.

use std::path::Path;

use homma_org::surface_keys::{
    MemberRegistration,
    hook_call,
    matchers_named_in,
    member_registrations,
    settings_registrations,
};

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn reg(event: &str, matcher: &str, runner: &str, args: &str) -> MemberRegistration {
    MemberRegistration {
        event:   event.to_string(),
        matcher: matcher.to_string(),
        runner:  runner.to_string(),
        args:    args.to_string(),
    }
}

const SETTINGS: &str = r#"{
  "hooks": {
    "PreToolUse": [
      { "matcher": "Bash", "hooks": [
        { "type": "command", "command": "bash \"$CLAUDE_PROJECT_DIR\"/.claude/hooks/a.sh --strict" },
        { "type": "command", "command": "echo not a hook" }
      ] }
    ],
    "SessionStart": [
      { "hooks": [
        { "type": "command", "command": ".claude/hooks/a.sh" },
        { "type": "command", "command": ".claude/hooks/a.sh" },
        { "type": "command", "command": ".claude/hooks/deeper/b.sh" }
      ] }
    ]
  }
}"#;

#[test]
fn a_member_s_registrations_are_read_by_the_hook_each_runs_with_every_way_it_is_run() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), ".claude/settings.json", SETTINGS);
    let read = member_registrations(&d.path().join(".claude/settings.json"));
    assert_eq!(read.keys().collect::<Vec<_>>(), ["a.sh"]);
    assert_eq!(read["a.sh"], [
        reg("PreToolUse", "Bash", "bash", "--strict"),
        reg("SessionStart", "", "", ""),
    ]);
    let v: serde_json::Value = serde_json::from_str(SETTINGS).unwrap();
    assert_eq!(settings_registrations(&v).len(), 5);
    assert_eq!(
        settings_registrations(&v)[1],
        ("PreToolUse", "Bash", "echo not a hook")
    );
}

#[test]
fn a_settings_file_not_there_or_not_parsing_gives_no_registration() {
    let d = tempfile::tempdir().unwrap();
    assert!(member_registrations(&d.path().join(".claude/settings.json")).is_empty());
    put(d.path(), ".claude/settings.json", "{ not json");
    assert!(member_registrations(&d.path().join(".claude/settings.json")).is_empty());
}

#[test]
fn a_command_names_the_hook_it_reaches_into_the_hooks_directory_by_any_prefix() {
    for (cmd, name, runner, args) in [
        (".claude/hooks/x.sh", "x.sh", "", ""),
        (
            "\"${CLAUDE_PROJECT_DIR}\"/.claude/hooks/x.sh a b",
            "x.sh",
            "",
            "a b",
        ),
        (
            "python3 /abs/.claude/hooks/x.py --y",
            "x.py",
            "python3",
            "--y",
        ),
    ] {
        let call = hook_call(cmd).unwrap();
        assert_eq!(
            (call.name.as_str(), call.runner.as_str(), call.args.as_str()),
            (name, runner, args),
            "{cmd}"
        );
    }
    assert!(hook_call("echo .claude/hooks/").is_none());
    assert!(hook_call(".claude/hooks/deeper/x.sh").is_none());
    assert!(hook_call("echo hi").is_none());
}

#[test]
fn a_hook_s_body_names_its_matchers_in_its_head_and_one_naming_none_gives_none() {
    let d = tempfile::tempdir().unwrap();
    put(
        d.path(),
        "named.sh",
        "#!/bin/sh\n# @matchers: Read, Write\nexit 0\n",
    );
    put(d.path(), "plain.sh", "#!/bin/sh\nexit 0\n");
    assert_eq!(
        matchers_named_in(&d.path().join("named.sh")),
        Some(vec!["Read".to_string(), "Write".to_string()])
    );
    assert_eq!(matchers_named_in(&d.path().join("plain.sh")), None);
    assert_eq!(matchers_named_in(&d.path().join("gone.sh")), None);
}
