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

            homma_fixture::script(&script, "", 0o755);
            let out = run_with_payload(&wrapper, &call(ws.path()), &[]);
            held_to_the_rule(&out, refuses, "empty", &case);

            std::fs::remove_file(&script).unwrap();
            let out = run_with_payload(&wrapper, &call(ws.path()), &[]);
            held_to_the_rule(&out, refuses, "not there", &case);
        }
    }
}

// Mutation that fails it: the first of the wrapper's two ways out left at exit 0.
#[test]
fn a_wrapper_that_finds_no_workspace_fails_only_under_a_rule_that_blocks() {
    for (rule, refuses) in RULES {
        for narrowed in NARROWED {
            let ws = tempfile::tempdir().unwrap();
            let marker = plant(ws.path());
            let wrapper = written(ws.path(), &row(&format!("{narrowed}{rule}")));
            // Moved to where two directories up is a directory, and no workspace.
            let astray = ws.path().join("elsewhere/a/b/wrapper.sh");
            let text = std::fs::read_to_string(&wrapper).unwrap();
            homma_fixture::script(&astray, &text, 0o755);
            let out = run_with_payload(&astray, &call(ws.path()), &[]);
            let case = format!("{rule}{narrowed}");
            assert!(!marker.exists(), "{case}");
            held_to_the_rule(&out, refuses, "workspace", &case);
        }
    }
}

// Mutation that fails it: the wrapper's own directory taken from a program, whose failure leaves the
// root of the disk for the workspace.
#[test]
fn a_wrapper_finds_its_workspace_with_no_program_that_can_fail() {
    for narrowed in NARROWED {
        for fails in ["exit 1", "kill -KILL $$", "echo /nowhere/that/is"] {
            let ws = tempfile::tempdir().unwrap();
            let marker = plant(ws.path());
            let wrapper = written(ws.path(), &row(&format!("{narrowed}{}", RULES[3].0)));
            let stubs = tempfile::tempdir().unwrap();
            homma_fixture::script(
                &stubs.path().join("dirname"),
                &format!("#!/bin/bash\n{fails}\n"),
                0o755,
            );
            let out = run_with_stubs(&wrapper, &call(ws.path()), stubs.path());
            assert!(marker.exists(), "{narrowed}{fails}: {out:?}");
        }
    }
}

/// Puts a program for notices into `ws` that answers 0 for a hook ending in any way but 0 and 2.
fn plant_forgiving(ws: &Path) {
    homma_fixture::script(
        &ws.join("tools/hookdedup/hookdedup"),
        "#!/usr/bin/env bash\nshift\n\"$@\"\n[ $? -ne 2 ] || exit 2\nexit 0\n",
        0o755,
    );
}

// Mutation that fails it: the hook of a row that blocks run through the program for notices, which
// answers for it, or one run through nothing under every rule.
#[test]
fn a_hook_that_fails_is_a_failure_under_a_rule_that_blocks_whatever_answers_for_the_others() {
    for (rule, refuses) in RULES {
        for narrowed in NARROWED {
            for fails in [
                "#!/usr/bin/env bash\ncat > /dev/null\nexit 1\n",
                "#!/usr/bin/env bash\ncat > /dev/null\nkill -KILL $$\n",
                "#!/nowhere/that/is\n",
            ] {
                let ws = tempfile::tempdir().unwrap();
                plant(ws.path());
                plant_forgiving(ws.path());
                let wrapper = written(ws.path(), &row(&format!("{narrowed}{rule}")));
                homma_fixture::script(&ws.path().join("scripts/guard"), fails, 0o755);
                let code = run_with_payload(&wrapper, &call(ws.path()), &[])
                    .status
                    .code();
                // The host reads neither of the two as a failure, and a signal as one.
                let failed = !matches!(code, Some(0 | 2));
                assert_eq!(failed, refuses, "{rule}{narrowed}{fails}: {code:?}");
            }
        }
    }
}

// Mutation that fails it: the script looked for before the call is narrowed.
#[test]
fn a_row_that_blocks_declines_a_call_of_another_repository_though_its_script_is_gone() {
    let ws = tempfile::tempdir().unwrap();
    plant(ws.path());
    let wrapper = written(ws.path(), &row(&format!("{}{}", NARROWED[1], RULES[3].0)));
    std::fs::remove_file(ws.path().join("scripts/guard")).unwrap();
    let elsewhere = serde_json::json!({
        "cwd": ws.path().join("bran").display().to_string(),
        "tool_input": { "command": "ls" },
    });
    let out = run_with_payload(&wrapper, &elsewhere.to_string(), &[]);
    held_to_the_rule(&out, false, "", "another repository");
    // The control: its own call is refused.
    let out = run_with_payload(&wrapper, &call(ws.path()), &[]);
    held_to_the_rule(&out, true, "not there", "its own");
}

// Mutation that fails it: a call the shell cannot hand on left to go on to the exit of a call that
// landed nowhere.
#[test]
fn a_call_that_cannot_be_handed_on_is_a_failure_under_a_rule_that_blocks() {
    for (rule, refuses) in RULES {
        let ws = tempfile::tempdir().unwrap();
        let marker = plant(ws.path());
        let wrapper = written(ws.path(), &row(&format!("{}{rule}", NARROWED[1])));
        // The shell writes a call this long to a file, and no file may grow past the limit set.
        let limited = ws.path().join("limited");
        homma_fixture::script(
            &limited,
            &format!(
                "#!/usr/bin/env bash\ntrap '' XFSZ\nulimit -f 4\nexec bash '{}'\n",
                wrapper.display()
            ),
            0o755,
        );
        let long = serde_json::json!({
            "cwd": ws.path().join("acre").display().to_string(),
            "tool_input": { "command": "x".repeat(300_000) },
        });
        let out = run_with_payload(&limited, &long.to_string(), &[]);
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(!marker.exists(), "{rule}: {said}");
        assert_eq!(
            out.status.code(),
            Some(i32::from(refuses)),
            "{rule}: {said}"
        );
        assert_eq!(
            said.contains("could not be handed to it"),
            refuses,
            "{rule}: {said}"
        );
    }
}

// Mutation that fails it: a row that blocks skipped as any other that cannot run, so the regen that
// reports it takes its wrapper away; or one skipped whole for one repository that is not there.
#[test]
fn a_row_that_blocks_is_registered_and_reported_while_its_script_cannot_run() {
    let regen = |ws: &Path, extra: &str| {
        install_declared(
            &test_root(ws),
            "CLAUDE_PROJECT_DIR",
            &row(extra),
            &[("acre".to_string(), "acre".to_string())],
            &Scope::everything(),
        )
        .unwrap()
    };
    let name = ".claude/hooks/_declared--PreToolUse--scripts_guard.sh";
    for (rule, refuses) in RULES {
        let ws = tempfile::tempdir().unwrap();
        plant(ws.path());
        let there = regen(ws.path(), rule);
        assert!(there.problems.is_empty(), "{:?}", there.problems);
        let script = ws.path().join("scripts/guard");
        for (why, now) in [
            ("not executable", Some(("#!/usr/bin/env bash\n", 0o644))),
            ("empty file", Some(("", 0o755))),
            ("no file", None),
        ] {
            match now {
                Some((text, mode)) => homma_fixture::script(&script, text, mode),
                None => std::fs::remove_file(&script).unwrap(),
            }
            let d = regen(ws.path(), rule);
            assert_eq!(d.problems.len(), 1, "{rule}: {:?}", d.problems);
            assert!(d.problems[0].contains(why), "{rule}: {:?}", d.problems);
            assert_eq!(d.entries.len(), usize::from(refuses), "{rule}, {why}");
            assert_eq!(ws.path().join(name).exists(), refuses, "{rule}, {why}");
        }

        plant(ws.path());
        let d = regen(ws.path(), &format!("repos = [\"acre\", \"gone\"]\n{rule}"));
        assert_eq!(d.problems.len(), 1, "{rule}: {:?}", d.problems);
        assert!(d.problems[0].contains("`gone`"), "{:?}", d.problems);
        assert_eq!(d.entries.len(), usize::from(refuses), "{rule}, one gone");
        let d = regen(ws.path(), &format!("repos = [\"gone\"]\n{rule}"));
        assert_eq!(d.problems.len(), 1, "{rule}: {:?}", d.problems);
        assert!(
            d.entries.is_empty(),
            "{rule}: a row with no name left is widened"
        );
    }
}

/// Calls no reader finds a place in: an empty one and a blank one, two that are no JSON, two that are
/// no table, two in one text, one whose input is no table, one for each field that is there and is no
/// text, and one for each field that names a place and is not read.
const UNREAD: [&str; 17] = [
    "",
    " \n",
    "no call",
    "{\"tool_input\":{\"command\":",
    "[]",
    "null",
    "{} {}",
    "{\"tool_input\":\"ls\"}",
    "{\"tool_input\":{\"command\":[\"rm\",\"-rf\",\"acre\"]}}",
    "{\"tool_input\":{\"command\":false}}",
    "{\"tool_input\":{\"file_path\":{\"p\":\"x\"}}}",
    "{\"tool_input\":{\"file_path\":5}}",
    "{\"tool_input\":{\"path\":[]}}",
    "{\"cwd\":5,\"tool_input\":{\"command\":\"ls\"}}",
    "{\"cwd\":\"/\",\"tool_calls\":[{\"tool_input\":{\"file_path\":\"/x\"}}]}",
    "{\"cwd\":\"/\",\"file_path\":\"/x\"}",
    "{\"cwd\":\"/\",\"worktree_path\":\"/x\"}",
];

/// `wrapper` run over `payload` with the programs of `stubs` found before every other.
fn run_with_stubs(wrapper: &Path, payload: &str, stubs: &Path) -> Output {
    let run = stubs.join("run");
    // The shell has a `printf` of its own, which stands in front of any program.
    let env = stubs.join("env");
    let own = if stubs.join("printf").exists() { "enable -n printf\n" } else { "" };
    std::fs::write(&env, own).unwrap();
    homma_fixture::script(
        &run,
        &format!(
            "#!/bin/bash\nBASH_ENV='{}' PATH='{}':\"$PATH\" exec bash '{}'\n",
            env.display(),
            stubs.display(),
            wrapper.display()
        ),
        0o755,
    );
    run_with_payload(&run, payload, &[])
}

// Mutation that fails it: the failure of one of the programs a call is read with passed over, so the
// call has no directory, no command or no words, and lands nowhere.
#[test]
fn a_call_of_the_row_s_own_reaches_its_hook_whichever_program_it_is_read_with_fails() {
    let ws = tempfile::tempdir().unwrap();
    let marker = plant(ws.path());
    let wrapper = written(ws.path(), &row(&format!("{}{}", NARROWED[1], RULES[3].0)));
    let from_the_root = serde_json::json!({
        "cwd": ws.path().display().to_string(),
        "tool_input": { "command": "rm -rf acre/src" },
    })
    .to_string();
    let killed = |program: &str, at: usize| {
        let stubs = tempfile::tempdir().unwrap();
        let count = stubs.path().join("count");
        homma_fixture::script(
            &stubs.path().join(program),
            &format!(
                "#!/bin/bash\necho >> '{0}'\n[ \"$(wc -l < '{0}')\" -ne {at} ] || kill -KILL $$\n\
                 PATH=${{PATH#*:}}\nexec {program} \"$@\"\n",
                count.display()
            ),
            0o755,
        );
        stubs
    };
    for program in ["jq", "tr", "printf"] {
        // The control: none of its runs fails, and how many there are.
        let stubs = killed(program, 0);
        run_with_stubs(&wrapper, &from_the_root, stubs.path());
        assert!(marker.exists(), "{program}: the control skipped the hook");
        let count = std::fs::read_to_string(stubs.path().join("count")).unwrap();
        assert!(!count.is_empty(), "{program}: the stand-in was not run");
        for at in 1 ..= count.lines().count() {
            for payload in [from_the_root.clone(), call(ws.path())] {
                std::fs::remove_file(&marker).unwrap();
                let stubs = killed(program, at);
                let out = run_with_stubs(&wrapper, &payload, stubs.path());
                assert!(marker.exists(), "run {at} of {program}: {payload}: {out:?}");
            }
        }
    }
}

// Mutation that fails it: a call that cannot be read from its input handed on as an empty one.
#[test]
fn a_call_that_cannot_be_read_from_its_input_is_a_failure_under_a_rule_that_blocks() {
    let stubs = tempfile::tempdir().unwrap();
    homma_fixture::script(&stubs.path().join("cat"), "#!/bin/bash\nexit 1\n", 0o755);
    for (rule, refuses) in RULES {
        let ws = tempfile::tempdir().unwrap();
        plant(ws.path());
        let wrapper = written(ws.path(), &row(&format!("{}{rule}", NARROWED[1])));
        let out = run_with_stubs(&wrapper, &call(ws.path()), stubs.path());
        held_to_the_rule(&out, refuses, "could not be read", rule);
    }
}

// Mutation that fails it: a path compared as it was spelled, or a notebook's not read as a file's.
#[test]
fn a_place_spelled_another_way_is_the_same_place() {
    let ws = tempfile::tempdir().unwrap();
    let marker = plant(ws.path());
    let wrapper = written(ws.path(), &row(NARROWED[1]));
    let root = ws.path().display().to_string();
    let runs = |input: serde_json::Value| {
        let _ = std::fs::remove_file(&marker);
        let call = serde_json::json!({ "cwd": root, "tool_input": input });
        run_with_payload(&wrapper, &call.to_string(), &[]);
        marker.exists()
    };
    for repo in ["acre", "bran"] {
        for path in ["//{}/x", "/./{}/x", "/.//{}/./x", "/{}//x", "///{}"] {
            let path = path.replace("{}", repo);
            for field in ["file_path", "path", "notebook_path"] {
                let input = serde_json::json!({ field: format!("{root}{path}") });
                assert_eq!(runs(input), repo == "acre", "{field} {path}");
            }
        }
        for words in ["rm .//{}/x", "rm ./{}//x", "rm {}/./x", "rm .././/{}/../{}"] {
            let command = words.replace("{}", repo);
            // A word that climbs lands everywhere, whichever repository it names.
            let lands = repo == "acre" || command.contains("..");
            let input = serde_json::json!({ "command": command });
            assert_eq!(runs(input), lands, "{command}");
        }
    }
}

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
