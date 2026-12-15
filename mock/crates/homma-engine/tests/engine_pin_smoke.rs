//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma engine pin` through the built binary, over a fixture remote holding an annotated and a
//! lightweight tag, with a recorder standing in for every program that builds.
//!
//! What the verb does with a pin, a row and a layer is asserted where it is built, in the core
//! crate; this holds what only the binary has: that the verb is found under `homma engine`, what
//! it says on which stream and with which exit status, that it reads the url the launcher told it
//! and nothing from standard input, and that it builds nothing.

#![cfg(unix)]

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const DIGEST: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const URL_VARIABLE: &str = "HOMMA_ENGINE_URL";
const TAG_PIN: &str = "# the engine\nhomma_tag = \"0.3.0\"\n";

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git would not start");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// A bare remote holding the tag `0.4.0`, annotated with a row, and the lightweight `0.4.1`; a
/// repository directory with its manifest; and a directory of programs that record each call.
struct Fixture {
    remote:   tempfile::TempDir,
    repo:     tempfile::TempDir,
    recorder: tempfile::TempDir,
    head:     String,
}

impl Fixture {
    fn new() -> Fixture {
        let remote = tempfile::tempdir().unwrap();
        let made = tempfile::tempdir().unwrap();
        git(remote.path(), &["init", "--quiet", "--bare"]);
        git(made.path(), &["init", "--quiet", "-b", "main"]);
        git(made.path(), &["config", "user.email", "t@t"]);
        git(made.path(), &["config", "user.name", "t"]);
        git(made.path(), &["config", "commit.gpgsign", "false"]);
        git(made.path(), &["config", "tag.gpgsign", "false"]);
        std::fs::write(made.path().join("f"), "x").unwrap();
        git(made.path(), &["add", "f"]);
        git(made.path(), &["commit", "--quiet", "-m", "feat: first"]);
        let head = git(made.path(), &["rev-parse", "HEAD"]);
        let message = format!(
            "0.4.0\n\n[homma_built.x86_64-unknown-linux-gnu]\nrev = \"{head}\"\nurl = \
             \"https://forge.test/o/x/releases/download/0.4.0/eng\"\nsha256 = \"{DIGEST}\"\n"
        );
        git(made.path(), &["tag", "-a", "0.4.0", "-m", &message]);
        git(made.path(), &["tag", "0.4.1"]);
        git(made.path(), &[
            "remote",
            "add",
            "origin",
            remote.path().to_str().unwrap(),
        ]);
        git(made.path(), &[
            "push",
            "--quiet",
            "origin",
            "main",
            "refs/tags/0.4.0",
            "refs/tags/0.4.1",
        ]);
        let repo = tempfile::tempdir().unwrap();
        std::fs::write(repo.path().join("homma.toml"), TAG_PIN).unwrap();
        let recorder = tempfile::tempdir().unwrap();
        for program in ["cargo", "rustc", "rustup"] {
            let path = recorder.path().join(program);
            let log = recorder.path().join("calls");
            std::fs::write(
                &path,
                format!(
                    "#!/bin/sh\necho \"{program} $*\" >> '{}'\nexit 1\n",
                    log.display()
                ),
            )
            .unwrap();
            std::process::Command::new("chmod")
                .arg("+x")
                .arg(&path)
                .status()
                .unwrap();
        }
        Fixture {
            remote,
            repo,
            recorder,
            head,
        }
    }

    fn manifest(&self) -> PathBuf {
        self.repo.path().join("homma.toml")
    }

    fn url(&self) -> String {
        format!("file://{}", self.remote.path().display())
    }

    /// The binary asked to move the pin, told the url the launcher would tell it, with the
    /// recorder's programs ahead of every other on the path.
    fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(assert_cmd::cargo::cargo_bin("homma-engine"));
        let path = std::env::var("PATH").unwrap_or_default();
        cmd.arg("--config")
            .arg(self.manifest())
            .args(args)
            .env("PATH", format!("{}:{path}", self.recorder.path().display()))
            .env(URL_VARIABLE, self.url())
            .env("HOME", self.repo.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        cmd
    }

    /// What was built: the recorder's log.
    fn builds(&self) -> String {
        std::fs::read_to_string(self.recorder.path().join("calls")).unwrap_or_default()
    }
}

/// What a run of the binary came to, with standard input left open and never written.
#[derive(Debug)]
struct Ran {
    code:   Option<i32>,
    stdout: String,
    stderr: String,
}

/// Everything `pipe` holds until it closes, read on a thread of its own so the child never waits on
/// a full pipe.
fn drained(mut pipe: impl Read + Send + 'static) -> JoinHandle<String> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

/// Run `cmd`, standard input open and unwritten, its output read as it is written, and give the
/// child's id where it does not end within `limit`, after it was ended and waited on: a verb that
/// reads standard input waits on it.
fn run_within(mut cmd: Command, limit: Duration) -> Result<Ran, u32> {
    let mut child = cmd.spawn().expect("the binary would not start");
    let held = child.stdin.take();
    let stdout = drained(child.stdout.take().expect("standard output is piped"));
    let stderr = drained(child.stderr.take().expect("standard error is piped"));
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if started.elapsed() > limit {
            let id = child.id();
            child.kill().unwrap();
            child.wait().unwrap();
            return Err(id);
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    drop(held);
    Ok(Ran {
        code:   status.code(),
        stdout: stdout.join().unwrap(),
        stderr: stderr.join().unwrap(),
    })
}

/// Run `cmd` as `run_within` does, and fail the test where it does not end within the minute.
fn run(cmd: Command) -> Ran {
    run_within(cmd, Duration::from_secs(60))
        .unwrap_or_else(|_| panic!("the verb did not end: it waits on its standard input"))
}

/// A shell running `script`, its three streams piped as the binary's are.
fn shell(script: &str) -> Command {
    let mut cmd = Command::new("sh");
    cmd.args(["-c", script])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

#[test]
fn a_run_that_fills_both_its_pipes_before_it_ends_is_read_while_it_runs() {
    // Mutation: the pipes read only once the child has ended, which leaves a child with more
    // output than a pipe holds waiting on its reader until the limit, fails here.
    let ran = run_within(
        shell("head -c 400000 /dev/zero | tr '\\0' o; head -c 400000 /dev/zero | tr '\\0' e >&2"),
        Duration::from_secs(30),
    )
    .expect("a child that writes and ends came to its end");
    assert_eq!(ran.code, Some(0));
    assert_eq!((ran.stdout.len(), ran.stderr.len()), (400_000, 400_000));
    assert!(ran.stdout.bytes().all(|b| b == b'o') && ran.stderr.bytes().all(|b| b == b'e'));
}

#[test]
fn a_run_that_does_not_end_is_ended_and_waited_on_so_none_is_left() {
    // Mutation: a child ended and never waited on stays a process of the test's own, which
    // `kill -0` still finds, fails here.
    let id = run_within(shell("exec sleep 60"), Duration::from_millis(300))
        .expect_err("a child that sleeps a minute ended within the limit");
    let found = Command::new("kill")
        .args(["-0", &id.to_string()])
        .output()
        .unwrap();
    assert!(!found.status.success(), "the child {id} is still there");
}

#[test]
fn the_pin_verb_is_found_under_the_engine_group() {
    // Mutation: the verb left out of the group, or the group out of the command line, makes the
    // help say no such command.
    let f = Fixture::new();
    let ran = run(f.command(&["engine", "--help"]));
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    // the verb is a line of the group's list of commands, not a word of its description
    assert!(
        ran.stdout
            .lines()
            .any(|l| l.trim_start().starts_with("pin ")),
        "{}",
        ran.stdout
    );
    let ran = run(f.command(&["engine", "pin", "--help"]));
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(
        ran.stdout.contains("RELEASE") || ran.stdout.contains("release"),
        "{}",
        ran.stdout
    );
}

#[test]
fn it_moves_the_pin_says_one_line_on_standard_output_and_builds_nothing() {
    // Mutation: a move that says nothing, says it on standard error, exits otherwise, builds
    // through cargo, or waits on standard input (the run is bound by the minute) fails here.
    let f = Fixture::new();
    let ran = run(f.command(&["engine", "pin", "0.4.0"]));
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(
        ran.stdout,
        "homma engine pin: moved homma_tag to 0.4.0, with rows for x86_64-unknown-linux-gnu\n"
    );
    assert_eq!(ran.stderr, "");
    let text = std::fs::read_to_string(f.manifest()).unwrap();
    assert!(
        text.contains("homma_tag = \"0.4.0\"") && text.contains(&f.head),
        "{text}"
    );
    assert_eq!(f.builds(), "", "nothing is built");
    // the second call says and writes nothing
    let again = run(f.command(&["engine", "pin", "0.4.0"]));
    assert_eq!(
        (again.code, again.stdout.as_str(), again.stderr.as_str()),
        (Some(0), "", "")
    );
}

#[test]
fn a_lightweight_tag_moves_the_pin_alone() {
    // Mutation: a lightweight tag refused, or read for rows, fails here.
    let f = Fixture::new();
    let ran = run(f.command(&["engine", "pin", "0.4.1"]));
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert_eq!(ran.stdout, "homma engine pin: moved homma_tag to 0.4.1\n");
    assert_eq!(
        std::fs::read_to_string(f.manifest()).unwrap(),
        TAG_PIN.replace("0.3.0", "0.4.1")
    );
}

#[test]
fn a_pin_refusal_is_one_line_on_standard_error_with_the_exit_of_a_command_that_reported() {
    // Mutation: a refusal that exits 0, 2 or panics, or says its line on standard output, fails
    // here; the manifest is left as it was.
    let f = Fixture::new();
    let ran = run(f.command(&["engine", "pin"]));
    assert_eq!((ran.code, ran.stdout.as_str()), (Some(1), ""));
    assert_eq!(
        ran.stderr,
        "homma engine pin: name the release to move the pin to\n"
    );
    let mut told_none = f.command(&["engine", "pin", "0.4.0"]);
    told_none.env_remove(URL_VARIABLE);
    let ran = run(told_none);
    assert_eq!((ran.code, ran.stdout.as_str()), (Some(1), ""));
    assert_eq!(
        ran.stderr,
        "homma engine pin: the engine was told no url its pin resolved against\n"
    );
    std::fs::write(
        f.repo.path().join("homma.local.toml"),
        "homma_tag = \"0.9.0\"\n",
    )
    .unwrap();
    let ran = run(f.command(&["engine", "pin", "0.4.0"]));
    assert_eq!(ran.code, Some(1));
    assert!(
        ran.stderr.contains("homma.local.toml") && ran.stderr.lines().count() == 1,
        "{}",
        ran.stderr
    );
    assert_eq!(std::fs::read_to_string(f.manifest()).unwrap(), TAG_PIN);
    assert_eq!(f.builds(), "");
}

#[test]
fn a_stale_row_is_named_on_standard_error_and_the_pin_still_moved() {
    // Mutation: a stale row named on standard output, or a note that ends the move, fails here.
    let f = Fixture::new();
    let old = format!(
        "{TAG_PIN}\n[homma_built.aarch64-apple-darwin]\nrev = \"{}\"\nurl = \"https://old.test/f\"\n\
         sha256 = \"{DIGEST}\"\n",
        "1".repeat(40)
    );
    std::fs::write(f.manifest(), &old).unwrap();
    let ran = run(f.command(&["engine", "pin", "0.4.0"]));
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(ran.stderr.contains("aarch64-apple-darwin") && ran.stderr.contains("left as it is"));
    assert!(
        ran.stdout.contains("moved homma_tag to 0.4.0"),
        "{}",
        ran.stdout
    );
    assert!(
        std::fs::read_to_string(f.manifest())
            .unwrap()
            .contains("https://old.test/f")
    );
}
