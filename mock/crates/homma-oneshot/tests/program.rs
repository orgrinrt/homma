//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The program with no key set, and with arguments it does not take: neither makes a request. A run
//! that has a key is not made here, since the program's address is the API's.

use std::io::Write;
use std::process::{Command, Output, Stdio};

/// The program over `args` with `content` on its input and its key variable set to `value`, or
/// unset. No value given here is a key, so no run asks the API.
fn run(args: &[&str], content: &str, value: Option<&str>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_homma-oneshot"));
    command.env_clear();
    if let Some(value) = value {
        command.env("HOMMA_ONESHOT_KEY", value);
    }
    let mut child = command
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // a program that ends before it reads its input closes it
    let _ = child.stdin.take().unwrap().write_all(content.as_bytes());
    child.wait_with_output().unwrap()
}

fn prompt() -> tempfile::NamedTempFile {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(b"the rules").unwrap();
    file
}

// Mutation: a missing key read as a fault, or an empty one as a key, fails the status.
#[test]
fn with_no_key_it_cannot_serve_and_says_so() {
    let file = prompt();
    let args = ["--model", "m", "--system-prompt-file", file.path().to_str().unwrap()];
    for value in [None, Some("")] {
        let out = run(&args, "a\n", value);
        let err = String::from_utf8(out.stderr).unwrap();
        assert_eq!(out.status.code(), Some(69), "{err}");
        assert!(out.stdout.is_empty());
        assert_eq!(err.lines().count(), 1, "{err}");
        assert!(err.contains("HOMMA_ONESHOT_KEY"), "{err}");
    }
}

// Mutation: a mistake in the call read as a service that is not available goes to the next command
// in silence, every time.
#[test]
fn a_call_it_cannot_read_is_a_fault() {
    let file = prompt();
    let path = file.path().to_str().unwrap();
    for (args, content) in [
        (&["--model", "m"][..], "a"),
        (&["--system-prompt-file", path], "a"),
        (
            &["--model", "m", "--system-prompt-file", "/no/such/file"],
            "a",
        ),
        (
            &["--model", "m", "--system-prompt-file", path, "--address", "http://x"],
            "a",
        ),
        (&["--model", "m", "--system-prompt-file"], "a"),
        (&["--model", "m", "--system-prompt-file", path], " \n"),
    ] {
        let out = run(args, content, None);
        let err = String::from_utf8(out.stderr).unwrap();
        assert_eq!(out.status.code(), Some(1), "{args:?}: {err}");
        assert!(
            out.stdout.is_empty() && err.lines().count() == 1,
            "{args:?}: {err}"
        );
    }
}

// Mutation: arguments taken as text by the call that panics end the program with no line of its own;
// one read with what is not text replaced is another model, or a file that is there.
#[cfg(unix)]
#[test]
fn an_argument_that_is_not_text_is_a_fault() {
    use std::os::unix::ffi::OsStrExt;
    let not_text = std::ffi::OsStr::from_bytes(b"no\xfftext");
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("no\u{fffd}text"), "the rules").unwrap();
    std::fs::write(dir.path().join("content"), "a\n").unwrap();
    for (before, after) in [
        (&[][..], &[][..]),
        (&["--model", "m", "--system-prompt-file"], &[]),
        (&["--model"], &["--system-prompt-file", "content"]),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_homma-oneshot"))
            .env_clear()
            .current_dir(dir.path())
            .args(before)
            .arg(not_text)
            .args(after)
            .stdin(std::fs::File::open(dir.path().join("content")).unwrap())
            .output()
            .unwrap();
        let err = String::from_utf8(out.stderr).unwrap();
        assert_eq!(out.status.code(), Some(1), "{before:?}: {err}");
        assert!(
            out.stdout.is_empty() && err.lines().count() == 1,
            "{before:?}: {err}"
        );
    }
}

// Mutation: a line that repeats what holds a break is two lines.
#[test]
fn a_break_in_an_argument_or_a_path_makes_no_second_line() {
    for args in [&["a\nb"][..], &["--model", "m", "--system-prompt-file", "/no\r\nsuch"]] {
        let out = run(args, "a\n", None);
        let err = String::from_utf8(out.stderr).unwrap();
        assert_eq!(out.status.code(), Some(1), "{args:?}: {err}");
        assert!(
            err.lines().count() == 1 && !err.contains('\r'),
            "{args:?}: {err:?}"
        );
    }
}

// Mutation: a value of two lines whose first is said, or that is taken as no key set.
#[test]
fn a_value_of_two_lines_is_a_fault_that_repeats_none_of_it() {
    let file = prompt();
    let args = ["--model", "m", "--system-prompt-file", file.path().to_str().unwrap()];
    let out = run(&args, "a\n", Some("made-up-first\nmade-up-second"));
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.status.code(), Some(1), "{err}");
    assert!(out.stdout.is_empty() && !err.contains("made-up"), "{err}");
}
