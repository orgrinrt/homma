//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface` run over a content repository, the host's config directory
//! under it.

use std::path::{Path, PathBuf};

use super::bin;
use super::seats::{put, run_git, seat, text};

/// The fixture of `tests/fixtures/surface/`: the rows of its tables, its
/// overlay and a present writer's literals, its hook rows of the user place,
/// its guarded lists, and the classes and the seat of the role `builder`.
pub const PRESENT: &[(&str, &str)] = &[
    ("homma.toml", include_str!("../fixtures/surface/homma.toml")),
    (
        "registry/tables.toml",
        include_str!("../fixtures/surface/registry/tables.toml"),
    ),
    (
        "registry/overlay.toml",
        include_str!("../fixtures/surface/registry/overlay.toml"),
    ),
    (
        "registry/literals.toml",
        include_str!("../fixtures/surface/registry/literals.toml"),
    ),
    (
        "registry/values.toml",
        include_str!("../fixtures/surface/registry/values.toml"),
    ),
    (
        "registry/classes.toml",
        include_str!("../fixtures/surface/registry/classes.toml"),
    ),
    (
        "lists/base.json",
        include_str!("../fixtures/surface/lists/base.json"),
    ),
    (
        "lists/building.json",
        include_str!("../fixtures/surface/lists/building.json"),
    ),
];

/// The fixture committed, with the role `builder` bound.
pub fn present() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    for (rel, text) in PRESENT {
        put(d.path(), rel, text);
    }
    put(d.path(), ".gitignore", super::seats::IGNORED_CLAUDE);
    run_git(d.path(), &["init", "-q"]);
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-q", "-m", "rows"]);
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    d
}

/// The words of the blessing [`blessed`] gives the fixture.
pub const BLESSING: &str = "blessed as listed";

/// `file` under `root` with `from` replaced by `to`, not staged.
pub fn edit(root: &Path, file: &str, from: &str, to: &str) {
    let path = root.join(file);
    let was = std::fs::read_to_string(&path).unwrap();
    assert!(was.contains(from), "{file} holds {from}");
    std::fs::write(&path, was.replace(from, to)).unwrap();
}

/// The fixture with `[surface] blessing` set to [`BLESSING`] and committed.
pub fn blessed() -> tempfile::TempDir {
    let d = present();
    edit(
        d.path(),
        "homma.toml",
        "[surface]\n",
        &format!("[surface]\nblessing = \"{BLESSING}\"\n"),
    );
    run_git(d.path(), &["commit", "-qam", "a blessing"]);
    d
}

/// `homma surface changes --check` over `root` with `message` in a file.
pub fn checked(root: &Path, message: &str) -> std::process::Output {
    let file = root.join(".git/MESSAGE");
    std::fs::write(&file, message).unwrap();
    over(root, &["changes", "--check", file.to_str().unwrap()])
}

/// The user settings a run over `root` wrote, parsed.
pub fn user(root: &Path) -> serde_json::Value {
    let path = config(root).join("settings.json");
    serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap()
}

/// The variables the fixture's rows name.
pub const VARIABLES: [&str; 4] =
    ["FIXTURE_MAX_OUTPUT", "FIXTURE_REGION", "FIXTURE_TOKEN", "FIXTURE_TURNS"];

/// `homma seat given --format <format> <args>` over `root`, in a session whose environment names no
/// seat.
pub fn given(root: &Path, format: &str, args: &[&str]) -> std::process::Output {
    bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["seat", "given", "--format", format])
        .args(args)
        .env_remove(super::seats::VAR)
        .output()
        .unwrap()
}

/// The host's config directory of a run over `root`.
pub fn config(root: &Path) -> PathBuf {
    root.join("host-config")
}

/// `homma surface <args>` over the content repository at `root`, the host's
/// config directory under it.
pub fn over(root: &Path, args: &[&str]) -> std::process::Output {
    over_in(root, args, &[])
}

/// `homma surface put <id>` over the content repository at `root` with
/// `value` on standard input, in a session's environment holding none of the
/// fixture's variables.
pub fn put_value(root: &Path, id: &str, value: &str) -> std::process::Output {
    std::fs::create_dir_all(config(root)).unwrap();
    let mut cmd = bin();
    cmd.arg("--config")
        .arg(root.join("homma.toml"))
        .args(["surface", "put", id])
        .env("CLAUDE_CONFIG_DIR", config(root))
        .write_stdin(value);
    for name in VARIABLES {
        cmd.env_remove(name);
    }
    cmd.output().unwrap()
}

/// The same, in a session's environment holding `vars` and none of the
/// fixture's variables beside them.
pub fn over_in(root: &Path, args: &[&str], vars: &[(&str, &str)]) -> std::process::Output {
    std::fs::create_dir_all(config(root)).unwrap();
    let mut cmd = bin();
    cmd.arg("--config")
        .arg(root.join("homma.toml"))
        .arg("surface")
        .args(args)
        .env("CLAUDE_CONFIG_DIR", config(root));
    for name in VARIABLES {
        cmd.env_remove(name);
    }
    for (name, value) in vars {
        cmd.env(name, value);
    }
    cmd.output().unwrap()
}
