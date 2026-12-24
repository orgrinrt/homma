//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A row of `[agent.hooks]` says where it is registered: the project's local
//! settings unless set, or the user settings. `args` belongs to a row of the
//! user place only, `repos` to a row of the project only, and `handler` to a row
//! of either, held to the same fields and the same failure rule.

use homma_api::agent_hooks::AGENT_EVENTS;
use homma_api::{AgentTable, HandlerValue, HookPlace};

fn parse(text: &str) -> Result<AgentTable, String> {
    toml::from_str::<AgentTable>(text).map_err(|e| e.to_string())
}

fn one(text: &str) -> homma_api::AgentHook {
    let t = parse(text).unwrap();
    let rows: Vec<_> = t.hooks.iter().map(|(_, r)| r.clone()).collect();
    assert_eq!(rows.len(), 1, "{text}");
    rows.into_iter().next().unwrap()
}

#[test]
fn a_row_naming_no_place_is_the_projects_and_keeps_its_repos() {
    let row = one("[[hooks.PreToolUse]]\nrun = \"scripts/guard\"\nrepos = [\"engine\"]\n");
    assert_eq!(row.place(), HookPlace::Project);
    assert_eq!(row.repos(), &["engine".to_string()]);
    assert!(row.args().is_empty());
    assert!(row.handler().is_empty());
    // and the project place said outright is the same row
    let said = one(
        "[[hooks.PreToolUse]]\nplace = \"project\"\nrun = \"scripts/guard\"\nrepos = \
         [\"engine\"]\n",
    );
    assert_eq!(said, row);
}

#[test]
fn a_row_of_the_user_place_reads_its_args_and_handler() {
    let row = one(
        "[[hooks.Stop]]\nplace = \"user\"\nrun = \"scripts/at-the-end\"\nargs = [\"--quiet\", \
         \"two words\"]\n[hooks.Stop.handler]\nasync = true\ntimeout = 30\nasyncRewake = \
         false\nrewakeSummary = \"done\"\n",
    );
    assert_eq!(row.place(), HookPlace::User);
    assert_eq!(row.run(), "scripts/at-the-end");
    assert_eq!(row.args(), &[
        "--quiet".to_string(),
        "two words".to_string()
    ]);
    assert_eq!(fields(&row), [
        "async",
        "asyncRewake",
        "rewakeSummary",
        "timeout"
    ]);
    assert!(row.repos().is_empty());
}

/// The names of the handler fields `row` carries.
fn fields(row: &homma_api::AgentHook) -> Vec<String> {
    let row = serde_json::to_value(row).unwrap();
    row["handler"]
        .as_object()
        .into_iter()
        .flat_map(|h| h.keys().cloned())
        .collect()
}

// Mutation that fails it: a row of the project whose handler is read and dropped, or one that loses
// its repositories for it.
#[test]
fn a_row_of_the_project_reads_its_handler_beside_its_repos() {
    let row = one(
        "[[hooks.PreToolUse]]\nrun = \"scripts/guard\"\nrepos = [\"engine\"]\nhandler = \
                   { async = false, timeout = 5, onFailure = \"block\" }\n",
    );
    assert_eq!(row.place(), HookPlace::Project);
    assert_eq!(row.repos(), &["engine".to_string()]);
    assert_eq!(fields(&row), ["async", "onFailure", "timeout"]);
}

#[test]
fn args_on_a_row_of_the_project_is_refused_naming_the_field() {
    let err = parse("[[hooks.Stop]]\nrun = \"x\"\nargs = [\"--quiet\"]\n").unwrap_err();
    assert!(err.contains("args"), "{err}");
    assert!(err.contains("project"), "{err}");
}

#[test]
fn repos_on_a_row_of_the_user_place_is_refused() {
    let err =
        parse("[[hooks.Stop]]\nplace = \"user\"\nrun = \"x\"\nrepos = [\"engine\"]\n").unwrap_err();
    assert!(err.contains("repos"), "{err}");
    assert!(err.contains("user"), "{err}");
}

#[test]
fn a_place_the_table_does_not_know_is_refused() {
    let err = parse("[[hooks.Stop]]\nplace = \"home\"\nrun = \"x\"\n").unwrap_err();
    assert!(err.contains("home"), "{err}");
}

// Mutation that fails it: a limit carried whatever it holds, which the host may drop the hook for.
#[test]
fn a_limit_that_is_no_whole_number_above_zero_is_refused_naming_the_field() {
    for place in PLACES {
        for value in ["\"5\"", "true", "0", "-1"] {
            for rule in ["", ", onFailure = \"block\""] {
                let err = guard(place, "PreToolUse", &format!("timeout = {value}{rule}"));
                assert!(
                    err.as_ref()
                        .is_err_and(|e| e.contains("`timeout`") && e.contains("above zero")),
                    "{place}, {value}: {err:?}"
                );
            }
        }
        // The control: the least there is.
        assert!(guard(place, "PreToolUse", "timeout = 1").is_ok(), "{place}");
    }
}

#[test]
fn a_handler_field_the_host_does_not_have_is_refused() {
    for place in PLACES {
        let err = guard(place, "Stop", "command = \"y\"").unwrap_err();
        assert!(err.contains("`command`"), "{place}: {err}");
        assert!(err.contains("the fields are async"), "{place}: {err}");
    }
}

#[test]
fn a_row_of_the_user_place_with_no_matcher_has_none_and_one_with_a_matcher_has_it() {
    let none = one("[[hooks.SessionStart]]\nplace = \"user\"\nrun = \"scripts/greet\"\n");
    assert_eq!(none.matcher(), "", "a row naming no matcher is given one");
    let blank =
        one("[[hooks.SessionStart]]\nplace = \"user\"\nmatcher = \" \"\nrun = \"scripts/greet\"\n");
    assert_eq!(blank.matcher(), "", "a blank matcher is none");
    let given = one(
        "[[hooks.PreToolUse]]\nplace = \"user\"\nmatcher = \"Bash\"\nrun = \"scripts/watch\"\n",
    );
    assert_eq!(given.matcher(), "Bash");
    let project = one("[[hooks.PreToolUse]]\nrun = \"scripts/guard\"\n");
    assert_eq!(
        project.matcher(),
        "*",
        "a row of the project is still registered for every tool"
    );
}

/// The two places a row may name.
const PLACES: [&str; 2] = ["user", "project"];

/// A row of the place `place` on `event` whose handler is `handler`.
fn guard(place: &str, event: &str, handler: &str) -> Result<AgentTable, String> {
    parse(&format!(
        "[[hooks.{event}]]\nplace = \"{place}\"\nrun = \"scripts/guard\"\nhandler = {{ {handler} }}\n"
    ))
}

// Mutation that fails it: the field left out of the host's own, or a word of it taken for none.
#[test]
fn a_row_says_by_either_of_the_host_s_words_what_its_failure_makes_of_the_call() {
    for place in PLACES {
        for word in ["block", "continue"] {
            let table = guard(
                place,
                "PreToolUse",
                &format!("timeout = 5, onFailure = \"{word}\""),
            )
            .unwrap();
            let (_, row) = table.hooks.iter().next().unwrap();
            assert_eq!(
                row.handler().get("onFailure"),
                Some(&HandlerValue::Text(word.to_string())),
                "{place}"
            );
        }
    }
}

// Mutation that fails it: the name of the field alone checked, so a word the host does not know is
// registered and the guard refuses nothing.
#[test]
fn a_failure_rule_the_host_has_no_word_for_is_refused_naming_the_two_it_has() {
    for place in PLACES {
        for value in ["\"blok\"", "\"Block\"", "\"\"", "true", "1"] {
            let err = guard(place, "PreToolUse", &format!("onFailure = {value}")).unwrap_err();
            assert!(err.contains("continue, block"), "{place}, {value}: {err}");
        }
    }
}

// Mutation that fails it: a row registered that says it refuses, and whose answer the host does not
// wait for.
#[test]
fn a_row_that_would_refuse_and_is_not_waited_for_is_refused_naming_the_field() {
    for (place, field) in PLACES
        .into_iter()
        .flat_map(|p| [(p, "async"), (p, "asyncRewake")])
    {
        for value in ["true", "\"true\"", "1"] {
            let err = guard(
                place,
                "PreToolUse",
                &format!("onFailure = \"block\", {field} = {value}"),
            );
            assert!(
                err.as_ref()
                    .is_err_and(|e| e.contains(&format!("a `{field}` that is not false"))),
                "{place}, {value}: {err:?}"
            );
        }
        // The controls: the field off, and a rule that lets the call go on.
        for handler in [
            format!("onFailure = \"block\", {field} = false"),
            format!("onFailure = \"continue\", {field} = true"),
        ] {
            assert!(
                guard(place, "PreToolUse", &handler).is_ok(),
                "{place}: {handler}"
            );
        }
    }
}

/// Every event of the host, and whether its documentation has a hook that fails under `block` refuse
/// what it was run for.
const REFUSES: [(&str, bool); 34] = [
    ("SessionStart", false),
    ("Setup", false),
    ("UserPromptSubmit", true),
    ("UserPromptExpansion", true),
    ("PreSkillShellCommand", true),
    ("PreToolUse", true),
    ("PermissionRequest", true),
    ("PermissionDenied", false),
    ("PostToolUse", false),
    ("PostToolUseFailure", false),
    ("PostToolBatch", true),
    ("Notification", false),
    ("MessageDisplay", false),
    ("SubagentStart", false),
    ("SubagentStop", false),
    ("TaskCreated", true),
    ("TaskCompleted", false),
    ("Stop", false),
    ("StopFailure", false),
    ("TeammateIdle", false),
    ("InstructionsLoaded", false),
    ("ConfigChange", true),
    ("CwdChanged", false),
    ("DirectoryAdded", false),
    ("FileChanged", false),
    ("WorktreeCreate", true),
    ("WorktreeRemove", true),
    ("PreCompact", true),
    ("PostCompact", false),
    ("PreModelSwitch", true),
    ("PostModelSwitch", false),
    ("Elicitation", true),
    ("ElicitationResult", true),
    ("SessionEnd", false),
];

// Mutation that fails it: an event left out of those a failure refuses on, or one added to them.
#[test]
fn a_row_says_that_its_failure_refuses_only_on_an_event_where_the_host_refuses() {
    assert_eq!(REFUSES.map(|(event, _)| event), AGENT_EVENTS);
    for (place, (event, refuses)) in PLACES.into_iter().flat_map(|p| REFUSES.map(|row| (p, row))) {
        let made = guard(place, event, "onFailure = \"block\"");
        if refuses {
            assert!(made.is_ok(), "{place}, {event}: {made:?}");
        } else {
            assert!(
                made.as_ref()
                    .is_err_and(|e| e.contains("the host refuses nothing on that event")),
                "{place}, {event}: {made:?}"
            );
        }
        assert!(
            guard(place, event, "onFailure = \"continue\"").is_ok(),
            "{place}, {event}"
        );
    }
}

// Mutation that fails it: the path written as it is, so a blank in it ends the program's name and a `;` the
// command; or quoted always, which writes every registration that stands again.
#[test]
fn the_command_of_a_row_of_the_user_place_runs_its_script_wherever_it_lies() {
    let command = |run: &str, root: &str| {
        one(&format!(
            "[[hooks.PreToolUse]]\nplace = \"user\"\nrun = {run:?}\nargs = [\"a b\", \"c\"]\n"
        ))
        .command(std::path::Path::new(root))
    };
    assert_eq!(
        command("scripts/watch", "/ws/one_2.3+x,y:z@%~-"),
        "/ws/one_2.3+x,y:z@%~-/scripts/watch 'a b' 'c'"
    );
    let ws = tempfile::tempdir().unwrap();
    for (dir, run) in [
        ("a blank", "scripts/watch"),
        ("it's", "scripts/watch"),
        ("plain", "scripts/x;touch${IFS}planted"),
        ("$(touch planted)", "scripts/`id`"),
        ("a\nline", "scripts/*"),
        ("m\u{e4}ki", "scripts/watch&"),
    ] {
        let root = ws.path().join(dir);
        homma_fixture::script(
            &root.join(run),
            "#!/bin/sh\nprintf '%s|' ran \"$@\"\n",
            0o755,
        );
        let out = std::process::Command::new("sh")
            .args(["-c", &command(run, root.to_str().unwrap())])
            .current_dir(ws.path())
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            "ran|a b|c|",
            "{dir:?} {run:?}: {out:?}"
        );
        assert!(!ws.path().join("planted").exists(), "{dir:?} {run:?}");
    }
}
