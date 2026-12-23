//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the wrapper of a row of the project does where it cannot run its hook, under each rule the
//! row may give, what it makes of a call it cannot read, and the line it is registered from.

use std::path::{Path, PathBuf};
use std::process::Output;

use homma_core::scope::Scope;

use super::*;
use crate::cmd::aggregate::chains_tests::{plant_repo, regen, run_with_payload};
use crate::cmd::aggregate::tests::test_root;

/// The handler of a row under each rule, and whether the host refuses a call whose hook fails then.
const RULES: [(&str, bool); 4] = [
    ("", false),
    ("handler = { timeout = 5 }\n", false),
    ("handler = { onFailure = \"continue\" }\n", false),
    ("handler = { onFailure = \"block\" }\n", true),
];

/// The rows' narrowing: none, and to one repository.
const NARROWED: [&str; 2] = ["", "repos = [\"acre\"]\n"];

/// The row of `scripts/guard` on `PreToolUse` with `extra` beneath it.
fn row(extra: &str) -> AgentTable {
    toml::from_str(&format!(
        "[[hooks.PreToolUse]]\nmatcher = \"Bash\"\nrun = \"scripts/guard\"\n{extra}"
    ))
    .unwrap()
}

/// `scripts/guard` under `ws`, which writes that it ran to the file handed back.
fn plant(ws: &Path) -> PathBuf {
    let marker = ws.join("fired");
    homma_fixture::script(
        &ws.join("scripts/guard"),
        &format!(
            "#!/usr/bin/env bash\ncat > /dev/null\n: > '{}'\n",
            marker.display()
        ),
        0o755,
    );
    marker
}

/// The wrapper written for `table`'s one row in `ws`.
fn written(ws: &Path, table: &AgentTable) -> PathBuf {
    let d = install_declared(
        &test_root(ws),
        "CLAUDE_PROJECT_DIR",
        table,
        &[("acre".to_string(), "acre".to_string())],
        &Scope::everything(),
    )
    .unwrap();
    assert!(d.problems.is_empty(), "{:?}", d.problems);
    ws.join(".claude/hooks/_declared--PreToolUse--scripts_guard.sh")
}

/// A shell call in the repository `acre` of `ws`.
fn call(ws: &Path) -> String {
    serde_json::json!({
        "cwd": ws.join("acre").display().to_string(),
        "tool_input": { "command": "ls" },
    })
    .to_string()
}

/// Holds `out` to what a wrapper does where it cannot run its hook: under a rule that refuses it
/// fails with one line naming the script and `why`, and under any other it declines at exit 0.
fn held_to_the_rule(out: &Output, refuses: bool, why: &str, case: &str) {
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.stdout.is_empty(), "{case}: {out:?}");
    if !refuses {
        assert_eq!(out.status.code(), Some(0), "{case}: {said}");
        return;
    }
    // Neither 0, no objection, nor 2, a refusal the hook did not make.
    assert_eq!(out.status.code(), Some(1), "{case}: {said}");
    assert_eq!(said.lines().count(), 1, "{case}: {said}");
    assert!(
        said.contains("scripts/guard") && said.contains(why),
        "{case}: {said}"
    );
}

// Mutation that fails it: a wrapper that declines whatever its row says, or one that fails under no
// rule.
#[test]
fn a_wrapper_whose_script_cannot_run_fails_only_under_a_rule_that_blocks() {
    for (rule, refuses) in RULES {
        for narrowed in NARROWED {
            let ws = tempfile::tempdir().unwrap();
            let marker = plant(ws.path());
            let wrapper = written(ws.path(), &row(&format!("{narrowed}{rule}")));
            let case = format!("{rule}{narrowed}");
            // The control: the hook runs while it is there.
            let ran = run_with_payload(&wrapper, &call(ws.path()), &[]);
            assert!(ran.status.success() && marker.exists(), "{case}: {ran:?}");

            let script = ws.path().join("scripts/guard");
            homma_fixture::script(&script, "#!/usr/bin/env bash\n", 0o644);
            let out = run_with_payload(&wrapper, &call(ws.path()), &[]);
            held_to_the_rule(&out, refuses, "not executable", &case);

            std::fs::remove_file(&script).unwrap();
            let out = run_with_payload(&wrapper, &call(ws.path()), &[]);
            held_to_the_rule(&out, refuses, "not there", &case);
        }
    }
}

// Mutation that fails it: the first of the wrapper's two ways out left at exit 0.
#[test]
fn a_wrapper_that_finds_no_workspace_fails_only_under_a_rule_that_blocks() {
    // A `dirname` that names a directory that is not there, so the wrapper finds no workspace.
    let lost = tempfile::tempdir().unwrap();
    homma_fixture::script(
        &lost.path().join("dirname"),
        "#!/bin/sh\necho /nowhere/that/is\n",
        0o755,
    );
    let path = format!(
        "{}:{}",
        lost.path().display(),
        std::env::var("PATH").unwrap()
    );
    for (rule, refuses) in RULES {
        for narrowed in NARROWED {
            let ws = tempfile::tempdir().unwrap();
            let marker = plant(ws.path());
            let wrapper = written(ws.path(), &row(&format!("{narrowed}{rule}")));
            let out = std::process::Command::new("bash")
                .arg(&wrapper)
                .env("PATH", &path)
                .stdin(std::process::Stdio::null())
                .output()
                .unwrap();
            let case = format!("{rule}{narrowed}");
            assert!(!marker.exists(), "{case}");
            held_to_the_rule(&out, refuses, "workspace", &case);
        }
    }
}

/// Calls no reader finds a place in: an empty one, two that are no JSON, one that is no object, and
/// one whose input is no table.
const UNREAD: [&str; 5] =
    ["", "no call", "{\"tool_input\":{\"command\":", "[]", "{\"tool_input\":\"ls\"}"];

// Mutation that fails it: a call that does not read taken for one that lands nowhere, so the hook is
// skipped at exit 0.
#[test]
fn a_call_that_does_not_read_is_handed_to_the_hook_of_a_narrowed_row() {
    let ws = tempfile::tempdir().unwrap();
    let marker = plant(ws.path());
    let wrapper = written(ws.path(), &row(NARROWED[1]));
    // The control: a call that reads and lands elsewhere.
    let elsewhere = serde_json::json!({
        "cwd": ws.path().join("bran").display().to_string(),
        "tool_input": { "command": "ls" },
    });
    run_with_payload(&wrapper, &elsewhere.to_string(), &[]);
    assert!(!marker.exists(), "a call in another repository ran the row");
    for unread in UNREAD {
        run_with_payload(&wrapper, unread, &[]);
        assert!(marker.exists(), "`{unread}` skipped the hook");
        std::fs::remove_file(&marker).unwrap();
    }
}

// Mutation that fails it: the reading of a call changed for the rows' wrappers and not for those of
// the members' hooks.
#[test]
fn a_call_that_does_not_read_is_handed_to_a_member_s_hook() {
    let ws = tempfile::tempdir().unwrap();
    let marker = ws.path().join("fired");
    let hook = format!(
        "#!/usr/bin/env bash\ncat > /dev/null\n: > '{}'\n",
        marker.display()
    );
    let repo = plant_repo(
        ws.path(),
        &[("guard.sh", &hook)],
        r#"{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":".claude/hooks/guard.sh"}]}]}}"#,
    );
    let (a, _) = regen(ws.path(), &repo);
    assert!(a.problems.is_empty(), "{:?}", a.problems);
    let wrapper = ws.path().join(".claude/hooks/acre--guard.sh");
    for unread in UNREAD {
        run_with_payload(&wrapper, unread, &[]);
        assert!(marker.exists(), "`{unread}` skipped the hook");
        std::fs::remove_file(&marker).unwrap();
    }
}

/// The lines `wrapper` is registered from.
fn lines(wrapper: &Path) -> Vec<String> {
    std::fs::read_to_string(wrapper)
        .unwrap()
        .lines()
        .filter(|l| l.starts_with("# registered by homma: "))
        .map(str::to_string)
        .collect()
}

// Mutation that fails it: the fields left off the line the registration is built from, or an empty
// table of them written on a row that gives none, which would replace every wrapper there is.
#[test]
fn a_wrapper_s_line_holds_the_handler_of_its_row_and_no_word_of_one_it_lacks() {
    let ws = tempfile::tempdir().unwrap();
    plant(ws.path());
    let bare = written(ws.path(), &row(""));
    assert_eq!(lines(&bare), [
        "# registered by homma: {\"args\":\"\",\"event\":\"PreToolUse\",\"matcher\":\"Bash\"}"
    ]);
    let ruled = written(
        ws.path(),
        &row("handler = { timeout = 5, onFailure = \"block\", rewakeSummary = \"two\\nlines\" }\n"),
    );
    let held = lines(&ruled);
    assert_eq!(held.len(), 1, "{held:?}");
    let json = held[0].strip_prefix("# registered by homma: ").unwrap();
    let line: serde_json::Value = serde_json::from_str(json).unwrap();
    assert_eq!(
        line["handler"],
        serde_json::json!({ "timeout": 5, "onFailure": "block", "rewakeSummary": "two\nlines" })
    );
}
