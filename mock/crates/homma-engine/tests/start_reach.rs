//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The reach: a remote asked for its references under `[start] reach_seconds` before a clone, the
//! ask ended with its group where nothing answers, and git's terminal turned off for a clone. No
//! test reaches a network: a remote is a command the test gives git to run, or a server the test
//! starts on the loopback address and ends itself.

#![cfg(target_os = "linux")]

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use support::http::asking;
use support::left::{Reaper, alive, left, noted};
use support::repos::{fixture, repository, table};
use support::start::{run, said};
use support::steps::{ran, step, step_output, wait};

/// The fixture: the repository `lib` at `remote`, read by the seat, and the step `a` that needs it
/// and writes a line of `ran` when it runs; the table says `reach_seconds` as `reach` does.
fn needing(remote: &str, reach: &str) -> tempfile::TempDir {
    let a = step(
        "a",
        &["sh", "-c", "echo run-a >> ran"],
        "repositories = [\"lib\"]",
    );
    fixture(
        &format!("{}{reach}", table()),
        &format!(
            "{}{}",
            repository("lib", Path::new(remote), Some("lib")),
            a.1
        ),
        &[("launching", "steps = [\"a\"]\nreads = [\"lib\"]")],
    )
}

/// A program of the fixture's own that writes its number and its child's, each with its start
/// time, into `pids` under `root` and then waits five minutes, as a command that never answers does.
fn never_answers(dir: &Path, root: &Path, name: &str) -> String {
    let path = dir.join(name);
    let pids = root.join("pids").display().to_string();
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\n{}\nsleep 300 &\n{}\nwait\n",
            noted("$$", &pids),
            noted("$!", &pids)
        ),
    )
    .unwrap();
    let mut mode = std::fs::metadata(&path).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o755);
    std::fs::set_permissions(&path, mode).unwrap();
    path.display().to_string()
}

/// The start of the source `startup` with `vars` in its environment, and the wait for its steps.
fn started(root: &Path, vars: &[(&str, &str)]) -> (std::process::Output, Duration) {
    let start = run(root, &[], "{\"source\":\"startup\"}", vars);
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    let began = Instant::now();
    (wait(root), began.elapsed())
}

/// What the ask of a remote that never answers left behind: nothing of it runs, no clone was made,
/// the step did not run, and the repository's line names the key.
fn gave_up(root: &Path, waited: &std::process::Output, took: Duration) {
    assert_eq!(waited.status.code(), Some(1), "{}", said(waited));
    assert!(
        took < Duration::from_secs(60),
        "the ask was ended at its limit: {took:?}"
    );
    let line = step_output(root, "a");
    assert!(
        line.contains("did not answer within 1 s") && line.contains("[start] reach_seconds"),
        "the repository's line names the limit and the key: {line:?}"
    );
    assert!(said(waited).contains("reach_seconds"), "{}", said(waited));
    assert!(ran(root).is_empty(), "the step that needs it is not run");
    assert!(!root.join("lib").exists(), "no clone was made");
    let left = left(root, "pids");
    assert!(!left.is_empty(), "the stand-in was asked");
    for process in &left {
        assert!(
            !alive(process),
            "the process {} was ended with the ask's group",
            process.pid
        );
    }
}

#[test]
fn a_remote_that_does_not_answer_within_the_reach_fails_its_repository_naming_the_key() {
    // Mutation: a reach with no limit waits the five minutes the stand-in does, which the bound in
    // `gave_up` fails; an ask ended without its group leaves the stand-in's processes alive.
    let tools = tempfile::tempdir().unwrap();
    let d = needing("ssh://example.invalid/lib.git", "reach_seconds = 1\n");
    let _reap = Reaper(d.path(), "pids");
    let ssh = never_answers(tools.path(), d.path(), "ssh-that-never-answers");
    let (waited, took) = started(d.path(), &[("GIT_SSH_COMMAND", &ssh)]);
    gave_up(d.path(), &waited, took);
}

#[test]
fn a_credential_helper_that_never_answers_is_a_remote_that_does_not_answer() {
    // Mutation: as above; a helper switched off by the reach would answer a clone with a refusal
    // and no line naming the key.
    let tools = tempfile::tempdir().unwrap();
    let server = asking();
    let d = needing(&server.url, "reach_seconds = 1\n");
    let _reap = Reaper(d.path(), "pids");
    let helper = never_answers(tools.path(), d.path(), "helper-that-never-answers");
    let value = format!("!{helper}");
    let (waited, took) = started(d.path(), &[
        ("GIT_CONFIG_COUNT", "1"),
        ("GIT_CONFIG_KEY_0", "credential.helper"),
        ("GIT_CONFIG_VALUE_0", &value),
        ("NO_PROXY", "127.0.0.1"),
        ("no_proxy", "127.0.0.1"),
    ]);
    gave_up(d.path(), &waited, took);
}

#[test]
fn an_ask_program_in_git_s_configuration_that_answers_is_run_and_the_clone_passes() {
    // Mutation: a reach or a clone that turns the ask program off, `GIT_ASKPASS` given empty, meets
    // the credential the server asks for with no answer and fails, so the step does not run.
    // A machine whose git has no `http-backend` cannot run the test, and it fails there, so a pass
    // is never shown by a machine that did not run it.
    let Some(program) = support::http::backend() else {
        panic!("this machine's git has no `http-backend`, so no remote that answers is served");
    };
    let tools = tempfile::tempdir().unwrap();
    let served = tempfile::tempdir().unwrap();
    support::committed_crate(served.path(), "source");
    let out = support::git()
        .arg("-C")
        .arg(served.path())
        .args(["clone", "-q", "--bare", "source", "lib.git"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let server = support::http::answering(&program, served.path());
    let d = needing(&server.url, "reach_seconds = 30\n");
    // The ask program says what it was asked on a line of `asked` and answers every question.
    let asked = tools.path().join("asked");
    let ask = tools.path().join("ask");
    std::fs::write(
        &ask,
        format!(
            "#!/bin/sh\necho \"$1\" >> {}\necho fixture\n",
            asked.display()
        ),
    )
    .unwrap();
    let mut mode = std::fs::metadata(&ask).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o755);
    std::fs::set_permissions(&ask, mode).unwrap();
    // git's configuration is the fixture's alone, its ask program in it; the machine's own ask
    // programs and helpers are out of the way.
    let config = tools.path().join("gitconfig");
    std::fs::write(&config, format!("[core]\n\taskPass = {}\n", ask.display())).unwrap();
    let config = config.display().to_string();
    let (waited, _) = started(d.path(), &[
        ("GIT_CONFIG_GLOBAL", &config),
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_ASKPASS", support::start::UNSET),
        ("SSH_ASKPASS", support::start::UNSET),
        ("NO_PROXY", "127.0.0.1"),
        ("no_proxy", "127.0.0.1"),
    ]);
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(ran(d.path()), ["run-a"], "the step that needs it ran");
    assert!(
        d.path().join("lib/Cargo.toml").is_file(),
        "the clone was made"
    );
    let questions = std::fs::read_to_string(&asked).unwrap_or_default();
    assert!(
        questions.contains("Username") && questions.contains("Password"),
        "the ask program was run: {questions:?}"
    );
}

#[test]
fn a_clone_of_a_remote_that_asks_for_a_credential_fails_at_once_with_gits_line() {
    // Mutation: a clone that leaves git's terminal as it was fails with git's line about the
    // terminal it could not open, not the line that prompts are disabled.
    let server = asking();
    let d = needing(&server.url, "reach_seconds = 30\n");
    // The machine may set the variable itself, which would hide a clone that does not pass it.
    let (waited, took) = started(d.path(), &[
        ("GIT_TERMINAL_PROMPT", support::start::UNSET),
        ("NO_PROXY", "127.0.0.1"),
        ("no_proxy", "127.0.0.1"),
    ]);
    assert_eq!(waited.status.code(), Some(1), "{}", said(&waited));
    assert!(
        took < Duration::from_secs(25),
        "it failed at once: {took:?}"
    );
    let file = step_output(d.path(), "a");
    assert!(
        file.contains("terminal prompts disabled"),
        "git's line: {file:?}"
    );
    assert!(ran(d.path()).is_empty());
}
