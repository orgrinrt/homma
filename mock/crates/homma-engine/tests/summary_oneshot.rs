//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `[summary] first` naming a mode of the engine: the engine starts its own file for it, whatever that
//! file is called and wherever it sits, and asks no `homma` of the path. No run here has a key, so no
//! request is made; `command` is a script of the test.

#![cfg(unix)]

mod support;

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

/// A workspace that names the mode, with the engine placed beside it under a name of its own and a
/// `homma` first on the path that writes down it was asked.
struct World {
    dir: tempfile::TempDir,
}

impl World {
    fn new() -> Self {
        let world = World {
            dir: tempfile::tempdir().unwrap(),
        };
        for at in ["ws", "bin", "elsewhere"] {
            fs::create_dir(world.path(at)).unwrap();
        }
        // Copied by a child, so this process never holds open a file that runs.
        let copied = Command::new("cp")
            .arg(env!("CARGO_BIN_EXE_homma-engine"))
            .arg(world.path("placed"))
            .status()
            .unwrap();
        assert!(copied.success());
        let answer = r#"{"is_error":false,"result":"- line 1: by the command"}"#;
        for (at, name) in [("bin/homma", "path"), ("command", "command")] {
            homma_fixture::script(
                &world.path(at),
                &format!(
                    "#!/bin/sh\ncat > /dev/null\necho \"{name} ${{HOMMA_ONESHOT_KEY-unset}}\" >> '{}'\n\
                     printf '%s\\n' '{answer}'\n",
                    world.path("calls").display()
                ),
                0o755,
            );
        }
        fs::write(
            world.path("ws/homma.toml"),
            format!(
                "{}\n[summary]\nenabled = true\ncommand = \"{}\"\nfirst = [\"homma\", \"oneshot\"]\n\
                 first_model = \"full-id\"\n",
                support::minimal_config_toml(),
                world.path("command").display(),
            ),
        )
        .unwrap();
        world
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// The placed engine over one line of text, started as the launcher starts it: from another
    /// directory, with the workspace named.
    fn summarise(&self, key: Option<&str>) -> Output {
        let path = std::env::var("PATH").unwrap();
        let mut command = Command::new(self.path("placed"));
        command
            .current_dir(self.path("elsewhere"))
            .env("HOME", self.dir.path())
            .env("PATH", format!("{}:{path}", self.path("bin").display()))
            .env_remove("HOMMA_ONESHOT_KEY")
            .arg("--dir")
            .arg(self.path("ws"))
            .args(["summarise", "--brief", "b"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(key) = key {
            command.env("HOMMA_ONESHOT_KEY", key);
        }
        let mut child = command.spawn().unwrap();
        child.stdin.take().unwrap().write_all(b"a\n").unwrap();
        child.wait_with_output().unwrap()
    }

    fn calls(&self) -> String {
        fs::read_to_string(self.path("calls")).unwrap_or_default()
    }
}

// Mutation: `homma` looked up on the path writes its line; a mode that is not there, or that does not
// start, says another reason than the key's.
#[test]
fn a_first_that_is_a_mode_of_the_engine_is_the_file_that_is_running() {
    let world = World::new();
    let out = world.summarise(None);
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(out.status.success(), "{err}");
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "- line 1: by the command\n"
    );
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(
        err.contains("`homma oneshot` cannot serve")
            && err.contains("no key is set in HOMMA_ONESHOT_KEY"),
        "{err}"
    );
    assert_eq!(world.calls(), "command unset\n");
}

// Mutation: a mode started without the environment finds no key, and `command` answers.
#[test]
fn the_mode_is_handed_the_variable_of_its_key() {
    let world = World::new();
    let out = world.summarise(Some("made-up-first\nmade-up-second"));
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "a\n", "{err}");
    assert!(
        err.contains("HOMMA_ONESHOT_KEY is no key") && !err.contains("made-up"),
        "{err}"
    );
    assert_eq!(world.calls(), "", "no other command is asked");
}
