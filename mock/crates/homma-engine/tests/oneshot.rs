//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma oneshot` with no key set, over a question it cannot read, and over a line the engine refuses:
//! none makes a request. A run that has a key is not made here, since the address is the API's.

use std::io::Write;
use std::process::{Command, Output, Stdio};

/// `homma oneshot` over `args` in an empty directory, with `content` on its input and its key variable
/// set to `value`, or unset. No value given here is a key, so no run asks the API.
fn run(args: &[&str], content: &str, value: Option<&str>) -> Output {
    let empty = tempfile::tempdir().unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_homma-engine"));
    command.env_clear().current_dir(empty.path());
    if let Some(value) = value {
        command.env("HOMMA_ONESHOT_KEY", value);
    }
    let mut child = command
        .arg("oneshot")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // a command that ends before it reads its input closes it
    let _ = child.stdin.take().unwrap().write_all(content.as_bytes());
    child.wait_with_output().unwrap()
}

/// `run` ended with `status`, nothing on its output and one line on its errors, which is given.
fn one_line(out: Output, status: i32, of: &str) -> String {
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(status), "{of}: {err}");
    assert!(out.stdout.is_empty(), "{of}");
    assert!(
        err.lines().count() == 1 && !err.contains('\r'),
        "{of}: {err:?}"
    );
    err
}

fn prompt() -> tempfile::NamedTempFile {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(b"the rules").unwrap();
    file
}

// Mutation: a missing key read as a fault, or an empty one as a key, fails the status; a manifest
// looked for ends it before the key is, since the directory holds none.
#[test]
fn with_no_key_it_cannot_serve_and_says_so() {
    let file = prompt();
    let args = ["--model", "m", "--system-prompt-file", file.path().to_str().unwrap()];
    for value in [None, Some(""), Some(" \n")] {
        let err = one_line(run(&args, "a\n", value), 69, "no key");
        assert!(err.contains("HOMMA_ONESHOT_KEY"), "{err}");
    }
}

// Mutation: a question that does not read taken for a service that is not available goes to the next
// command in silence, every time.
#[test]
fn a_question_it_cannot_read_is_a_fault() {
    let file = prompt();
    let path = file.path().to_str().unwrap();
    for (path, content) in [("/no/such/file", "a"), ("/no\r\nsuch", "a"), (path, " \n")] {
        let args = ["--model", "m", "--system-prompt-file", path];
        one_line(run(&args, content, None), 1, path);
    }
}

// Mutation: a flag read by nothing is asked without what it named, an address among them.
#[test]
fn a_line_it_cannot_read_is_refused_as_any_line_is() {
    let file = prompt();
    let path = file.path().to_str().unwrap();
    for args in [
        &["--model", "m"][..],
        &["--system-prompt-file", path],
        &["--model", "m", "--system-prompt-file"],
        &["--model", "m", "--system-prompt-file", path, "--address", "http://x"],
        &["--model", "m", "--system-prompt-file", path, "more"],
    ] {
        let err = one_line(run(args, "a", None), 2, &args.join(" "));
        assert!(err.starts_with("homma: "), "{err}");
    }
}

// Mutation: a value of two lines whose first is said, or that is taken as no key set.
#[test]
fn a_value_of_two_lines_is_a_fault_that_repeats_none_of_it() {
    let file = prompt();
    let args = ["--model", "m", "--system-prompt-file", file.path().to_str().unwrap()];
    let out = run(&args, "a\n", Some("made-up-first\nmade-up-second"));
    let err = one_line(out, 1, "two lines");
    assert!(!err.contains("made-up"), "{err}");
}
