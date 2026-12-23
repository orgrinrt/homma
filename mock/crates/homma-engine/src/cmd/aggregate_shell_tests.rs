//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Every script homma writes for the host is bash, and answers the same where another shell runs it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use homma_api::AgentTable;
use homma_core::scope::Scope;

use super::chains_tests::{plant_repo, regen};
use super::tests::test_root;
use crate::cmd::declared::install_declared;
use crate::cmd::gates::install_workspace_gate;
use crate::cmd::gates::tests::a_path_without_jq;
use crate::cmd::nudge::NUDGES_PREFIX;
use crate::cmd::util::bounded;

/// A hook that says it ran and with what.
const SAYS: &str = "#!/usr/bin/env bash\necho \"ran $* over $(cat)\"\n";

/// Every kind of script homma writes for the host, in `ws`: a member's wrapper, a row's under no
/// rule, narrowed and under one that blocks, the notices' and the gate.
fn every_script(ws: &Path) -> Vec<PathBuf> {
    let repo = plant_repo(
        ws,
        &[("guard.sh", SAYS)],
        r#"{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":".claude/hooks/guard.sh"}]}]}}"#,
    );
    let (member, _) = regen(ws, &repo);
    assert!(member.problems.is_empty(), "{:?}", member.problems);
    let mut table = String::new();
    for (name, extra) in [
        ("bare", ""),
        ("narrowed", "repos = [\"acre\"]\n"),
        (
            "blocks",
            "repos = [\"acre\"]\nhandler = { onFailure = \"block\" }\n",
        ),
    ] {
        homma_fixture::script(&ws.join("scripts").join(name), SAYS, 0o755);
        table.push_str(&format!(
            "[[hooks.PreToolUse]]\nmatcher = \"Bash\"\nrun = \"scripts/{name}\"\n{extra}"
        ));
    }
    table.push_str(
        "[[nudges]]\nname = \"r\"\nevent = \"Stop\"\nsays = \"x\"\nstrength = \"inform\"\n",
    );
    let table: AgentTable = toml::from_str(&table).unwrap();
    let repos = [("acre".to_string(), "acre".to_string())];
    let rows = install_declared(
        &test_root(ws),
        "CLAUDE_PROJECT_DIR",
        &table,
        &repos,
        &Scope::everything(),
    )
    .unwrap();
    assert!(rows.problems.is_empty(), "{:?}", rows.problems);
    install_workspace_gate(&test_root(ws), "CLAUDE_PROJECT_DIR", &repos).unwrap();
    let all: BTreeSet<PathBuf> = std::fs::read_dir(ws.join(".claude/hooks"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert_eq!(all.len(), 6, "{all:?}");
    all.into_iter().collect()
}

/// A shell of this machine that is not bash, whatever it goes by.
fn another_shell() -> &'static str {
    ["/bin/sh", "/bin/dash", "/bin/ksh"]
        .into_iter()
        .find(|shell| {
            Command::new(shell)
                .args(["-c", "[ -z \"${BASH_VERSION:-}\" ]"])
                .status()
                .is_ok_and(|status| status.success())
        })
        .expect("every shell of this machine is bash, so these tests have nothing to run under")
}

/// A workspace with every script homma writes for the host.
struct Laid {
    /// Held so the directory outlives its scripts.
    _ws:     tempfile::TempDir,
    scripts: Vec<PathBuf>,
    /// The `PATH` its scripts run with, one directory.
    path:    String,
}

impl Laid {
    fn new() -> Self {
        let ws = tempfile::tempdir().unwrap();
        // With no `jq` a wrapper hands every call on and the gate denies it, so each says something.
        let path = a_path_without_jq(ws.path());
        homma_fixture::script(
            &Path::new(&path).join("homma"),
            "#!/bin/sh\necho \"asked $*\"\n",
            0o755,
        );
        let scripts = every_script(ws.path());
        Self {
            _ws: ws,
            scripts,
            path,
        }
    }

    /// The exit of `script` run by `shell` over a call, with what it printed on each stream.
    fn under(&self, shell: &str, script: &Path) -> (Option<i32>, String, String) {
        let mut command = Command::new(shell);
        command
            .arg(script)
            .arg("--x")
            .env("PATH", &self.path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let child = bounded::spawn(&mut command).unwrap();
        let limit = Duration::from_secs(20);
        let ran = bounded::run(child, "{\"tool_input\":{\"command\":\"ls\"}}", limit)
            .unwrap_or_else(|cut| panic!("{shell} {}: {cut:?}", script.display()));
        let (out, err) = ran.text();
        (ran.status.code(), out, err)
    }
}

// Mutation that fails it: the line that hands a script to bash left out of one of them, or handing on
// no arguments. The script then ends at its first line that only bash reads, with 2 or with 0 and
// nothing said.
#[test]
fn every_script_homma_writes_for_the_host_answers_the_same_under_another_shell() {
    let laid = Laid::new();
    for script in &laid.scripts {
        let bash = laid.under("bash", script);
        assert!(
            bash.0 == Some(0) && !bash.1.is_empty(),
            "the control, {}: {bash:?}",
            script.display()
        );
        assert_eq!(
            laid.under(another_shell(), script),
            bash,
            "{}",
            script.display()
        );
    }
}

// Mutation that fails it: the `bash` that is found given the script without being asked. The script then
// starts itself again until the bound ends it. Or the two ends taken for one another.
#[test]
fn no_script_is_started_where_the_bash_it_finds_is_another_shell_and_a_guard_refuses() {
    let laid = Laid::new();
    let bash = Path::new(&laid.path).join("bash");
    std::fs::remove_file(&bash).unwrap();
    std::os::unix::fs::symlink(another_shell(), &bash).unwrap();
    for script in &laid.scripts {
        for shell in [another_shell(), bash.to_str().unwrap()] {
            let answer = laid.under(shell, script);
            let shown = format!("{shell} {}: {answer:?}", script.display());
            let (exit, out, err) = answer;
            assert_eq!(out, "", "{shown}");
            let name = script.file_name().unwrap().to_string_lossy();
            if name.starts_with(NUDGES_PREFIX) {
                assert_eq!((exit, err.as_str()), (Some(0), ""), "{shown}");
            } else {
                assert_eq!(exit, Some(2), "{shown}");
                assert_eq!(err.lines().count(), 1, "{shown}");
                assert!(
                    err.contains("`bash`") && err.contains("another shell"),
                    "{shown}"
                );
            }
        }
    }
}
