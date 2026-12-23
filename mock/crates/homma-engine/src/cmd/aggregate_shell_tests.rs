//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Every script homma writes for the host is bash, and answers the same where another shell runs it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use homma_api::AgentTable;
use homma_core::scope::Scope;

use super::chains_tests::{plant_repo, regen};
use super::tests::test_root;
use crate::cmd::declared::install_declared;
use crate::cmd::gates::install_workspace_gate;
use crate::cmd::gates::tests::a_path_without_jq;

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

// Mutation that fails it: the line that hands a script to bash left out of one of them, or handing on
// no arguments. Under a `sh` that is not bash the script then ends at its first line that only bash
// reads, with 2 or with 0 and nothing said.
#[test]
fn every_script_homma_writes_for_the_host_answers_the_same_under_another_shell() {
    let ws = tempfile::tempdir().unwrap();
    // With no `jq` a wrapper hands every call on and the gate denies it, so each says something.
    let path = a_path_without_jq(ws.path());
    homma_fixture::script(
        &Path::new(&path).join("homma"),
        "#!/bin/sh\necho \"asked $*\"\n",
        0o755,
    );
    let call = ws.path().join("call");
    std::fs::write(&call, "{\"tool_input\":{\"command\":\"ls\"}}").unwrap();
    for script in every_script(ws.path()) {
        let under = |shell: &str| {
            let out = Command::new(shell)
                .arg(&script)
                .arg("--x")
                .env("PATH", &path)
                .stdin(Stdio::from(std::fs::File::open(&call).unwrap()))
                .output()
                .unwrap();
            (
                out.status.code(),
                String::from_utf8_lossy(&out.stdout).into_owned(),
                String::from_utf8_lossy(&out.stderr).into_owned(),
            )
        };
        let bash = under("bash");
        assert!(
            bash.0 == Some(0) && !bash.1.is_empty(),
            "the control, {}: {bash:?}",
            script.display()
        );
        assert_eq!(under("/bin/sh"), bash, "{}", script.display());
    }
}
