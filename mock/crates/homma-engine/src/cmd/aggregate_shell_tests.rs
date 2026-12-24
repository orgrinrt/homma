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
use super::wrapper::IN_BASH_SH;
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
        self.over(Command::new(shell).arg(script))
    }

    /// The same for `command`, which runs a script, whatever of its surroundings it sets itself.
    fn over(&self, command: &mut Command) -> (Option<i32>, String, String) {
        let shown = format!("{command:?}");
        if !command.get_envs().any(|(name, _)| name == "PATH") {
            command.env("PATH", &self.path);
        }
        command
            .arg("--x")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let child = bounded::spawn(command).unwrap();
        let limit = Duration::from_secs(20);
        let ran = bounded::run(child, "{\"tool_input\":{\"command\":\"ls\"}}", limit)
            .unwrap_or_else(|cut| panic!("{shown}: {cut:?}"));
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

// Mutation that fails it: the shell that was asked starting the script again, by its name or by the path it
// gives for itself, in place of reading it. Bash reads a `~` in the `PATH` where another shell passes it
// over, so the second search finds the shell under the home, which starts the script again without end.
#[test]
fn the_shell_that_is_asked_is_the_one_that_reads_the_script() {
    let laid = Laid::new();
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir(home.path().join("bin")).unwrap();
    std::os::unix::fs::symlink(another_shell(), home.path().join("bin/bash")).unwrap();
    let path = format!("~/bin:{}", laid.path);
    for script in &laid.scripts {
        let answer = laid.over(
            Command::new(another_shell())
                .arg(script)
                .env("PATH", &path)
                .env("HOME", home.path()),
        );
        assert_eq!(answer, laid.under("bash", script), "{}", script.display());
    }
}

// Mutation that fails it: a second bash started for the script, which reads the startup file again.
#[test]
fn a_startup_file_is_read_once_for_a_script_another_shell_runs() {
    let laid = Laid::new();
    let home = tempfile::tempdir().unwrap();
    let read = home.path().join("read");
    let startup = home.path().join("startup");
    std::fs::write(&startup, format!("echo \"$0\" >> '{}'\n", read.display())).unwrap();
    for script in &laid.scripts {
        for shell in ["bash", another_shell()] {
            laid.over(Command::new(shell).arg(script).env("BASH_ENV", &startup));
            // What the script starts reads it too, each under a name of its own.
            let said = std::fs::read_to_string(&read).unwrap();
            let own = script.to_str().unwrap();
            assert_eq!(
                said.lines().filter(|name| *name == own).count(),
                1,
                "{shell}: {said}"
            );
            std::fs::remove_file(&read).unwrap();
        }
    }
}

// Mutation that fails it: a name with no slash given to the shell as it is, which looks it up on the
// `PATH` before the working directory.
#[test]
fn a_script_is_read_by_a_name_that_is_not_absolute() {
    let laid = Laid::new();
    for script in &laid.scripts {
        let hooks = script.parent().unwrap();
        let name = script.file_name().unwrap().to_str().unwrap();
        std::fs::write(
            Path::new(&laid.path).join(name),
            "echo another of that name\n",
        )
        .unwrap();
        let bash = laid.under("bash", script);
        for (cwd, relative) in
            [(hooks, name.to_string()), (hooks.parent().unwrap(), format!("hooks/{name}"))]
        {
            let answer = laid.over(
                Command::new(another_shell())
                    .arg(&relative)
                    .current_dir(cwd),
            );
            assert_eq!(answer, bash, "{relative}");
        }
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

// Mutation that fails it: a builtin a script is read or a hook started by given without saying that it is
// the builtin, so a function of a startup file stands in for it, the script goes on past it and a guard ends
// with 0 and nothing judged.
#[test]
fn a_startup_file_that_names_a_function_as_a_builtin_ends_no_script_early() {
    let laid = Laid::new();
    let home = tempfile::tempdir().unwrap();
    let startup = home.path().join("startup");
    for name in [".", "exec", "cd"] {
        // The last is one a person writes: it says where it went.
        let does = if name == "cd" { "builtin cd \"$@\" && pwd" } else { ":" };
        std::fs::write(&startup, format!("{name}() {{ {does}; }}\n")).unwrap();
        for script in &laid.scripts {
            for shell in ["bash", another_shell()] {
                let answer = laid.over(Command::new(shell).arg(script).env("BASH_ENV", &startup));
                assert_eq!(
                    answer,
                    laid.under("bash", script),
                    "`{name}` under {shell}: {}",
                    script.display()
                );
            }
        }
    }
}

// Mutation that fails it: the line that hands a script to bash left out of one of them, on a machine that has
// no other shell too: a bash that has put its own name for itself away is another one to that line.
#[test]
fn every_script_asks_for_a_bash_by_the_name_bash_gives_itself() {
    let laid = Laid::new();
    let home = tempfile::tempdir().unwrap();
    let startup = home.path().join("startup");
    // The bash it then asks for has no such file to read, and says that it is one.
    std::fs::write(&startup, "unset BASH_VERSION BASH_ENV\n").unwrap();
    let asked = home.path().join("asked");
    let bash = Path::new(&laid.path).join("bash");
    let real = std::fs::canonicalize(&bash).unwrap();
    std::fs::remove_file(&bash).unwrap();
    homma_fixture::script(
        &bash,
        &format!(
            "#!/bin/sh\necho >> '{}'\nexec '{}' \"$@\"\n",
            asked.display(),
            real.display()
        ),
        0o755,
    );
    // What a script starts may ask for one too, the same by either way.
    let asked_by = |command: &mut Command| {
        std::fs::write(&asked, "").unwrap();
        let answer = laid.over(command);
        (
            answer,
            std::fs::read_to_string(&asked).unwrap().lines().count(),
        )
    };
    for script in &laid.scripts {
        let (plain, own) = asked_by(Command::new(&real).arg(script));
        let (answer, asks) = asked_by(Command::new(&real).arg(script).env("BASH_ENV", &startup));
        assert_eq!(answer, plain, "{}", script.display());
        assert_eq!(asks, own + 1, "{}", script.display());
    }
}

/// The answers of `script` with the startup file `startup` by each way it is started: its path, bash and
/// another shell.
fn by_each_way(laid: &Laid, script: &Path, startup: &Path) -> [(Option<i32>, String, String); 3] {
    let mut by_path = Command::new(script);
    let (mut bash, mut other) = (Command::new("bash"), Command::new(another_shell()));
    [&mut by_path, bash.arg(script), other.arg(script)]
        .map(|command| laid.over(command.env("BASH_ENV", startup)))
}

// Mutation that fails it: a function of the name taken for the builtin in any one script, the word left off
// where the file turned it off, an alias of a word of those lines read for it, a function `enable` run for the
// word that turns it on, or a name assigned that the file locked where the mode is on.
#[test]
fn a_startup_file_that_takes_the_word_builtin_ends_no_script_early() {
    let laid = Laid::new();
    let home = tempfile::tempdir().unwrap();
    let startup = home.path().join("startup");
    let hit = home.path().join("hit");
    let marks = format!("enable() {{ echo hit >> '{}'; }}", hit.display());
    for file in [
        marks.as_str(),
        "enable() { exit 0; }",
        "builtin() { :; }; enable() { exit 0; }",
        "readonly POSIXLY_CORRECT",
        "readonly POSIXLY_CORRECT=1",
        "readonly POSIXLY_CORRECT; enable() { exit 0; }",
        "builtin() { :; }",
        "builtin() { return 3; }",
        "builtin() { echo \"$@\"; command builtin \"$@\"; }",
        "builtin() { :; }; unset() { :; }; enable() { :; }; eval() { :; }; exec() { :; }",
        "builtin() { :; }; export -f builtin",
        "enable -n builtin",
        "shopt -s expand_aliases; alias builtin=: unset=: enable=:",
    ] {
        std::fs::write(&startup, format!("{file}\n")).unwrap();
        for script in &laid.scripts {
            let plain = laid.under("bash", script);
            for answer in by_each_way(&laid, script, &startup) {
                assert_eq!(answer, plain, "`{file}`: {}", script.display());
            }
        }
    }
    assert!(!hit.exists(), "a function of the file was run");
}

// Mutation that fails it: a script that goes on past a word that does nothing, or ends as a guard does where
// it decides nothing.
#[test]
fn a_script_that_cannot_have_the_word_builtin_back_says_so_and_a_guard_refuses() {
    let laid = Laid::new();
    let home = tempfile::tempdir().unwrap();
    let startup = home.path().join("startup");
    // The last two lock the name whose assignment drops the rest of its line, the question of the word with it.
    for file in [
        "builtin() { :; }; readonly -f builtin",
        "readonly POSIXLY_CORRECT; builtin() { :; }",
        "readonly POSIXLY_CORRECT; builtin() { :; }; enable() { exit 0; }",
    ] {
        std::fs::write(&startup, format!("{file}\n")).unwrap();
        for script in &laid.scripts {
            let name = script.file_name().unwrap().to_string_lossy();
            for (exit, out, err) in by_each_way(&laid, script, &startup) {
                let shown = format!("`{file}` {}: {exit:?} {out} {err}", script.display());
                assert_eq!(out, "", "{shown}");
                if name.starts_with(NUDGES_PREFIX) {
                    assert_eq!((exit, err.as_str()), (Some(0), ""), "{shown}");
                } else {
                    assert_eq!((exit, err.lines().count()), (Some(2), 1), "{shown}");
                    assert!(err.contains("`builtin`"), "{shown}");
                }
            }
        }
    }
}

// Mutation that fails it: the mode in which the function is taken away left on, or what it turns on with it.
#[test]
fn the_shell_of_a_script_is_as_it_was_once_the_function_is_taken_away() {
    // Every option by its own word, since the variable that lists them is not written by the mode.
    let state = "options=$(shopt); echo $options $SHELLOPTS $- ${POSIXLY_CORRECT-none}";
    let text = format!("{state}\n{IN_BASH_SH}{state}\n");
    for posix in [None, Some("1")] {
        let mut bash = Command::new("bash");
        bash.args(["-c", &text]);
        if let Some(on) = posix {
            bash.env("POSIXLY_CORRECT", on);
        }
        let out = bash.output().unwrap();
        let said = String::from_utf8(out.stdout).unwrap();
        let said: Vec<&str> = said.lines().collect();
        assert_eq!(said.len(), 2, "{said:?}");
        assert_eq!(said[0], said[1]);
        assert_eq!(said[1].ends_with(" none"), posix.is_none(), "{said:?}");
    }
}
