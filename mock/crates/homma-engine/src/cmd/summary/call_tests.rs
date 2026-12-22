//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A first command that runs past its limit, which is given here and not waited out.

use super::*;

// Mutation: a limit passed read as one that cannot serve runs the command, whose answer is then
// given.
#[cfg(unix)]
#[test]
fn a_first_that_runs_past_its_limit_is_a_failed_call_and_the_command_is_not_asked() {
    let dir = tempfile::tempdir().unwrap();
    let script = |name: &str, body: &str| {
        let path = dir.path().join(name);
        homma_fixture::script(
            &path,
            &format!("#!/bin/sh\ncat > /dev/null\n{body}\n"),
            0o755,
        );
        path.display().to_string()
    };
    let asked = |first: &str| {
        Asked {
            first:   Some(First {
                command: FirstCommand::new(vec![script("first", first)]).unwrap(),
                model:   "m".into(),
                limit:   Duration::from_millis(500),
            }),
            command: Command {
                program: script("command", "echo '{\"result\":\"by the command\"}'"),
                model:   "m".into(),
                limit:   SUMMARY_LIMIT,
            },
            passed:  Cell::new(false),
        }
    };
    let late = asked("sleep 30").ask("s", "c");
    assert!(
        late.as_ref()
            .is_err_and(|why| why.starts_with("the call: ")),
        "{late:?}"
    );
    // the control: the same pair where the first cannot serve
    assert_eq!(
        asked("exit 69").ask("s", "c").as_deref(),
        Ok("by the command")
    );
}
