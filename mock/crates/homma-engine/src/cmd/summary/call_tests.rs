//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A first command that runs past its limit, which is given here and not waited out, and one that
//! prints what the engine's own mode does.

#![cfg(unix)]

use homma_api::Argv;
use homma_oneshot::Reply;

use super::*;

/// A pass whose first command reads its input and ends in the shell lines `first`, given `limit`, and
/// whose command answers `by the command`.
fn asked(dir: &tempfile::TempDir, first: &str, limit: Duration) -> Asked {
    let script = |name: &str, body: &str| {
        let path = dir.path().join(name);
        homma_fixture::script(
            &path,
            &format!("#!/bin/sh\ncat > /dev/null\n{body}\n"),
            0o755,
        );
        path.display().to_string()
    };
    Asked {
        first:   Some(First {
            command: FirstCommand::try_from(Argv::One(script("first", first))).unwrap(),
            model: "m".into(),
            limit,
        }),
        command: Command {
            program: script("command", "echo '{\"result\":\"by the command\"}'"),
            model:   "m".into(),
            limit:   SUMMARY_LIMIT,
        },
        passed:  Cell::new(false),
    }
}

// Mutation: a limit passed read as one that cannot serve runs the command, whose answer is then
// given.
#[test]
fn a_first_that_runs_past_its_limit_is_a_failed_call_and_the_command_is_not_asked() {
    let dir = tempfile::tempdir().unwrap();
    let short = Duration::from_millis(500);
    let late = asked(&dir, "sleep 30", short).ask("s", "c");
    assert!(
        late.as_ref()
            .is_err_and(|why| why.starts_with("the call: ")),
        "{late:?}"
    );
    // the control: the same pair where the first cannot serve
    assert_eq!(
        asked(&dir, "exit 69", short).ask("s", "c").as_deref(),
        Ok("by the command")
    );
}

// Mutation: a field of the mode's line under another name, or a status other than the one read here,
// is an answer the pass does not take.
#[test]
fn what_the_mode_says_is_what_the_pass_reads() {
    let dir = tempfile::tempdir().unwrap();
    let through = |reply: &Reply| {
        let (line, status) = reply.line();
        let said = if status == 0 { "" } else { " >&2" };
        let body = format!("cat <<'LINE'{said}\n{line}\nLINE\nexit {status}");
        asked(&dir, &body, SUMMARY_LIMIT).ask("s", "c")
    };
    let text = "- line 1: \"a\" \\ b\n- line 2: \u{e9}";
    assert_eq!(through(&Reply::Answer(text.into())).as_deref(), Ok(text));
    assert_eq!(
        through(&Reply::CannotServe("no key".into())).as_deref(),
        Ok("by the command")
    );
    assert_eq!(
        through(&Reply::Fault("a\nfault".into())),
        Err("a fault".into())
    );
}
