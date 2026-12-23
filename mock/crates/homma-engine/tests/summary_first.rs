//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The command `[summary] first` names, asked before `command`: its answer, the exit that says it
//! cannot serve, and any other end. Both commands are scripts of the test, which write down each
//! run of theirs, so no model is asked.

#![cfg(unix)]

mod support;

use std::fs;
use std::path::PathBuf;

/// A made-up value of the first command's key variable.
const MADE_UP: &str = "made-up-key-value";

/// A line of JSON a command prints as its answer.
fn answer(text: &str) -> String {
    format!("printf '%s\\n' '{{\"is_error\":false,\"result\":\"{text}\"}}'")
}

/// A repository with `[summary]` on, `first` and `command` scripts in it.
struct World {
    dir: tempfile::TempDir,
}

impl World {
    /// `first` ends in the shell lines `first`, or is no file where there are none; `command`
    /// answers. Each writes its name, its model and the key variable it sees on a line of `calls`.
    fn new(first: Option<&str>) -> Self {
        let world = World {
            dir: tempfile::tempdir().unwrap(),
        };
        let script = |name: &str, end: &str| {
            homma_fixture::script(
                &world.path(name),
                &format!(
                    "#!/bin/sh\nmodel=\nwhile [ $# -gt 0 ]; do [ \"$1\" = --model ] && model=$2; shift; done\ncat > \
                     /dev/null\necho \"{name} $model ${{HOMMA_ONESHOT_KEY-unset}}\" >> '{}'\n{end}\n",
                    world.path("calls").display()
                ),
                0o755,
            );
        };
        if let Some(first) = first {
            script("first", first);
        }
        script("command", &answer("- line 1: by the command"));
        support::seats::run_git(world.dir.path(), &["init", "-q"]);
        world.manifest(true);
        world
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn manifest(&self, enabled: bool) {
        fs::write(
            self.path("homma.toml"),
            format!(
                "{}\n[summary]\nenabled = {enabled}\ncommand = \"{}\"\nfirst = \"{}\"\nfirst_model = \"full-id\"\n",
                support::minimal_config_toml(),
                self.path("command").display(),
                self.path("first").display()
            ),
        )
        .unwrap();
    }

    /// The engine over `args` with `text` piped in: whether it exited 0, its output, its errors.
    fn run(&self, args: &[&str], text: &str) -> (bool, String, String) {
        let out = support::bin()
            .current_dir(self.dir.path())
            .env("HOME", self.dir.path())
            .env("HOMMA_ONESHOT_KEY", MADE_UP)
            .args(["--config", self.path("homma.toml").to_str().unwrap()])
            .args(args)
            .write_stdin(text)
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    }

    fn summarise(&self, text: &str) -> (bool, String, String) {
        self.run(&["summarise", "--brief", "b"], text)
    }

    /// The runs of the two commands, in order.
    fn calls(&self) -> Vec<String> {
        fs::read_to_string(self.path("calls"))
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect()
    }

    /// Every file kept under the ask's cache.
    fn kept(&self) -> usize {
        ["partials", "answers"]
            .iter()
            .filter_map(|d| fs::read_dir(self.path(".git/homma/ask").join(d)).ok())
            .map(Iterator::count)
            .sum()
    }
}

// Mutation: a pass that never asks the first command, or that asks `command` as well, fails the
// calls; one that hands the first `model` and not `first_model` fails the model written there.
#[test]
fn the_first_commands_answer_is_taken_and_the_command_is_not_run() {
    let world = World::new(Some(&answer("- line 1: by the first")));
    let (ok, said, err) = world.summarise("a\n");
    assert!(ok, "{err}");
    assert_eq!(said, "> - line 1: by the first\n");
    assert_eq!(err, "");
    assert_eq!(world.calls(), [format!("first full-id {MADE_UP}")]);
}

// Mutation: a first that is asked again for the second part writes a third call; a line said per
// part fails the count; the variable left on the command's run writes its value there.
#[test]
fn a_first_that_cannot_serve_hands_the_whole_run_on_and_says_so_once() {
    let world = World::new(Some("echo 'no key is set' >&2\necho second >&2\nexit 69"));
    // two parts, since one request holds under 300 000 bytes
    let text = format!("{}\n", "x".repeat(99)).repeat(3500);
    let (ok, said, err) = world.summarise(&text);
    assert!(ok, "{err}");
    assert!(said.starts_with("> part 1 of 2") && said.contains("by the command"));
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(
        err.contains("no key is set") && !err.contains("second"),
        "{err}"
    );
    assert_eq!(world.calls(), [
        format!("first full-id {MADE_UP}"),
        "command haiku unset".to_string(),
        "command haiku unset".to_string(),
    ]);
}

// Mutation: a first that does not start read as a failed call gives no summary.
#[test]
fn a_first_that_does_not_start_cannot_serve() {
    let world = World::new(None);
    let (ok, said, err) = world.summarise("a\n");
    assert!(ok, "{err}");
    assert_eq!(said, "> - line 1: by the command\n");
    assert!(err.contains("did not start"), "{err}");
    assert_eq!(world.calls(), ["command haiku unset"]);
}

// Mutation: any end but the one status read as one that cannot serve runs the command.
#[test]
fn any_other_end_of_the_first_is_a_failed_call_and_the_command_is_not_run() {
    let marked = "printf '%s\\n' '{\"is_error\":true,\"result\":\"refused by it\"}'";
    for (end, why) in [
        ("echo 'a fault' >&2\nexit 1", "a fault"),
        ("echo 'near it' >&2\nexit 70", "near it"),
        ("kill -KILL $$", "the command said nothing"),
        ("echo not json", "no JSON result"),
        (marked, "refused by it"),
        (&answer(""), "the answer was empty"),
        (&answer("no line of a summary"), "no summary line"),
    ] {
        let world = World::new(Some(end));
        let (ok, said, err) = world.summarise("a\n");
        assert!(ok, "{end}: {err}");
        assert_eq!(said, "a\n", "{end}: the output is whole");
        assert!(err.contains(why), "{end}: {err}");
        assert_eq!(world.calls().len(), 1, "{end}: {:?}", world.calls());
    }
}

// Mutation: arguments left out, put after the call's, or a text split at its space, is another line.
#[test]
fn the_arguments_of_a_list_come_before_the_calls_and_a_text_is_one_program() {
    let world = World::new(None);
    let program = world.path("a program");
    homma_fixture::script(
        &program,
        &format!(
            "#!/bin/sh\ncat > /dev/null\necho \"$#|$1|$2|$3\" >> '{}'\n{}\n",
            world.path("calls").display(),
            answer("- line 1: by the first")
        ),
        0o755,
    );
    let manifest = fs::read_to_string(world.path("homma.toml")).unwrap();
    let named = format!("first = \"{}\"", world.path("first").display());
    assert!(manifest.contains(&named));
    for first in [
        format!("first = [\"{}\", \"a mode\", \"b\"]", program.display()),
        format!("first = [\"{}\"]", program.display()),
        format!("first = \"{}\"", program.display()),
    ] {
        fs::write(world.path("homma.toml"), manifest.replace(&named, &first)).unwrap();
        let (ok, said, err) = world.summarise("a\n");
        assert!(
            ok && said == "> - line 1: by the first\n",
            "{first}: {said}{err}"
        );
    }
    assert_eq!(world.calls(), [
        "6|a mode|b|--model",
        "4|--model|full-id|--system-prompt-file",
        "4|--model|full-id|--system-prompt-file",
    ]);
}

// Mutation: a pass that builds or runs its first command before it reads that it is off.
#[test]
fn with_the_pass_off_neither_command_is_run() {
    let world = World::new(Some(&answer("- line 1: by the first")));
    world.manifest(false);
    let (ok, said, err) = world.summarise("a\n");
    assert!(ok, "{err}");
    assert_eq!(said, "a\n");
    assert!(world.calls().is_empty(), "{:?}", world.calls());
}

// Mutation: an empty answer kept is found under the cache and given to the ask made again; a key
// that leaves the first command out gives its answer to a configuration that names another.
#[test]
fn an_empty_answer_of_either_command_is_not_kept_and_a_filled_one_is_kept_by_who_answers() {
    let ask = ["ask", "what", "is", "it"];
    for first in [answer(""), format!("exit 69\n{}", answer(""))] {
        let world = World::new(Some(&first));
        homma_fixture::script(
            &world.path("command"),
            &format!("#!/bin/sh\ncat > /dev/null\n{}\n", answer("  ")),
            0o755,
        );
        let (ok, said, _) = world.run(&ask, "alpha\n");
        assert!(!ok && said.is_empty(), "{first}: {said}");
        assert_eq!(world.kept(), 0, "{first}");
    }
    // the control: a filled answer is kept, and another first command is asked again
    let filled = answer("=== chunk 1 ===\\n- line 1: alpha\\nAnswer: alpha, line 1");
    let world = World::new(Some(&filled));
    let (ok, _, err) = world.run(&ask, "alpha\n");
    assert!(ok, "{err}");
    let (asked, kept) = (world.calls().len(), world.kept());
    assert!(asked > 0 && kept > 0, "{asked} calls, {kept} kept");
    assert!(world.run(&ask, "alpha\n").0);
    assert_eq!(
        world.calls().len(),
        asked,
        "the same names are given what was kept"
    );
    fs::rename(world.path("first"), world.path("other")).unwrap();
    let manifest = fs::read_to_string(world.path("homma.toml")).unwrap();
    let renamed = manifest.replace(
        world.path("first").to_str().unwrap(),
        world.path("other").to_str().unwrap(),
    );
    assert_ne!(renamed, manifest);
    fs::write(world.path("homma.toml"), renamed).unwrap();
    assert!(world.run(&ask, "alpha\n").0);
    assert!(
        world.calls().len() > asked,
        "another first command is asked"
    );
}
