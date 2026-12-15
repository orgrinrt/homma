//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The place writer's lock is on the place's directory, so a run leaves no
//! file of homma's beside a place or the shared file, and a clone stays clean.

mod support;

use std::collections::BTreeSet;
use std::path::Path;

use support::bin;
use support::seats::{put, run_git, text};
use support::surface::{config, over, present};

/// What a clone ignores of what homma writes into it: the project's local
/// settings, the wrappers, the rendered index of identities at its default
/// path, and the host's config directory of the fixture.
const IGNORED: &str =
    "/.claude/settings.local.json\n/.claude/hooks/\n/.shared/.index/\n/host-config/\n";

/// The names directly in `dir`.
fn names(dir: &Path) -> BTreeSet<String> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

/// `homma agent regen` over the fixture, its manifest's own rows only.
fn regen(root: &Path) -> std::process::Output {
    bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["agent", "regen", "--skip-cargo-mock", "--skip-configs", "--skip-surfaces"])
        .env("CLAUDE_CONFIG_DIR", config(root))
        .output()
        .unwrap()
}

#[test]
fn a_regen_and_a_write_leave_no_file_of_homma_s_beside_a_place_and_the_clone_clean() {
    let d = present();
    put(d.path(), ".gitignore", IGNORED);
    put(d.path(), ".claude/settings.json", "{ \"ownKey\": 1 }\n");
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &[
        "commit",
        "-qm",
        "what the clone ignores and its shared file",
    ]);
    for run in [regen(d.path()), over(d.path(), &["write"]), regen(d.path())] {
        assert!(run.status.success(), "{}", text(&run));
        assert_eq!(
            run_git(d.path(), &[
                "status",
                "--porcelain",
                "--untracked-files=all"
            ]),
            "",
            "the clone is clean"
        );
        assert_eq!(
            names(&config(d.path())),
            BTreeSet::from(["homma".to_string(), "settings.json".to_string()]),
            "beside the user settings"
        );
        let claude = names(&d.path().join(".claude"));
        assert!(
            claude
                .iter()
                .all(|n| ["settings.json", "settings.local.json", "hooks"].contains(&n.as_str())),
            "beside the project's local settings and the shared file: {claude:?}"
        );
    }
}

#[test]
fn a_write_reads_the_user_settings_only_under_the_lock_on_their_directory() {
    let d = present();
    let home = config(d.path());
    std::fs::create_dir_all(&home).unwrap();
    let file = home.join("settings.json");
    // The user settings are a pipe, so the test sees the moment a run first
    // opens them to read, and can ask then whether the lock is held.
    let made = std::process::Command::new("mkfifo")
        .arg(&file)
        .status()
        .unwrap();
    assert!(made.success());
    let mut cmd = std::process::Command::new(assert_cmd::cargo::cargo_bin("homma-engine"));
    cmd.arg("--config")
        .arg(d.path().join("homma.toml"))
        .args(["surface", "write"])
        .env("CLAUDE_CONFIG_DIR", &home)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    for name in support::surface::VARIABLES {
        cmd.env_remove(name);
    }
    let mut writing = cmd.spawn().unwrap();
    let (opened, pipe) = std::sync::mpsc::channel();
    let at = file.clone();
    std::thread::spawn(move || {
        let end = std::fs::OpenOptions::new().write(true).open(&at).unwrap();
        opened.send(end).unwrap();
    });
    let mut pipe = loop {
        if let Ok(end) = pipe.try_recv() {
            break end;
        }
        if let Some(status) = writing.try_wait().unwrap() {
            // The thread waiting on the pipe is let go before failing.
            drop(std::fs::File::open(&file));
            panic!("the write ended, {status}, before it read the user settings");
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    // The run has the user settings open: their directory's lock is held now,
    // or the read is outside it.
    let dir = std::fs::File::open(&home).unwrap();
    let locked = match dir.try_lock() {
        Ok(()) => {
            dir.unlock().unwrap();
            false
        },
        Err(std::fs::TryLockError::WouldBlock) => true,
        Err(std::fs::TryLockError::Error(e)) => panic!("{e}"),
    };
    // A file in the pipe's place for any later read, then the pipe's text.
    let next = home.join("settings.json.next");
    std::fs::write(&next, "{}\n").unwrap();
    std::fs::rename(&next, &file).unwrap();
    std::io::Write::write_all(&mut pipe, b"{}\n").unwrap();
    drop(pipe);
    let out = writing.wait_with_output().unwrap();
    assert!(
        locked,
        "the user settings were read with no lock on their directory"
    );
    assert!(out.status.success(), "{}", text(&out));
}
