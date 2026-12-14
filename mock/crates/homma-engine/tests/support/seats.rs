//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The content repository of the seat fixture under `tests/fixtures/seats/`,
//! committed, and `homma seat` run over it.

use std::fs;
use std::path::{Path, PathBuf};

use super::{bin, git};

pub const MANIFEST: &str = include_str!("../fixtures/seats/homma.toml");
pub const CLASSES: &str = include_str!("../fixtures/seats/registry/classes.toml");
pub const SEATS: &str = include_str!("../fixtures/seats/registry/seats.toml");
/// The templates the fixture's classes name, each with where the corpus holds it. The fixture files
/// carry the suffix `.persona`, which no document template of the repository has.
pub const TEMPLATES: [(&str, &str); 2] = [
    (
        ".shared/agents/coordinating.md.tmpl",
        include_str!("../fixtures/seats/agents/coordinating.persona"),
    ),
    (
        ".shared/agents/reviewing.md.tmpl",
        include_str!("../fixtures/seats/agents/reviewing.persona"),
    ),
];

/// The ignore file of a fixture that is a git work tree and has homma write into it: the paths a
/// writer of homma's writes in a tree, each of which it asks git of before it writes.
pub const IGNORED: &str =
    "/.claude/settings.local.json\n/.claude/agents/\n/.claude/hooks/\n/homma.local.toml\n";

/// The same without the clone's own file, for a fixture that tracks `homma.local.toml` as a layer
/// of its manifest.
pub const IGNORED_CLAUDE: &str =
    "/.claude/settings.local.json\n/.claude/agents/\n/.claude/hooks/\n";

/// The variable the fixture's `[session] role_var` names.
pub const VAR: &str = "HOMMA_SEAT_TEST_ROLE";

/// Write `text` at `rel` under `root`, making its directories.
pub fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// git at `root` with an identity of its own, its output where it succeeds.
pub fn run_git(root: &Path, args: &[&str]) -> String {
    let out = git()
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .arg("-C")
        .arg(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// The content repository of the fixture, committed, with `homma.local.toml`
/// ignored and holding `local`.
pub fn content(local: Option<&str>) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "homma.toml", MANIFEST);
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "registry/seats.toml", SEATS);
    for (rel, body) in TEMPLATES {
        put(d.path(), rel, body);
    }
    put(d.path(), ".gitignore", IGNORED);
    run_git(d.path(), &["init", "-q"]);
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-q", "-m", "rows"]);
    if let Some(role) = local {
        put(
            d.path(),
            "homma.local.toml",
            &format!("[session]\nrole = \"{role}\"\n"),
        );
    }
    d
}

/// The fixture's seat rows added to the git work tree at `root`, everything in it committed, and the
/// seat the role `role` names bound there: the record of a start that binds, which the agent files
/// are generated from. The fixture's role `coordinator` binds a seat that dispatches the class
/// `reviewer` and runs the facet of the class `coordinator`, so it is given both files.
pub fn bind_as(root: &Path, role: &str) {
    put(root, "registry/seats.toml", SEATS);
    run_git(root, &["add", "."]);
    run_git(root, &["commit", "-q", "-m", "rows"]);
    let out = seat(root, Some(role), &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
}

/// `homma seat <args>` over the content repository at `root`, the variable set
/// to `var` where it is given and removed where not, and the host's config
/// directory under `root`, so no run reads the machine's own.
pub fn seat(root: &Path, var: Option<&str>, args: &[&str]) -> std::process::Output {
    let mut cmd = bin();
    cmd.arg("--config")
        .arg(root.join("homma.toml"))
        .arg("seat")
        .args(args)
        .env("CLAUDE_CONFIG_DIR", super::surface::config(root))
        .env_remove(VAR);
    if let Some(v) = var {
        cmd.env(VAR, v);
    }
    cmd.output().unwrap()
}

/// What a run printed, its output and then its errors.
pub fn text(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// The binding record of the clone at `root`, under its common git directory.
pub fn record_path(root: &Path) -> PathBuf {
    root.join(".git/homma/seat.toml")
}

pub fn record(root: &Path) -> Option<String> {
    fs::read_to_string(record_path(root)).ok()
}

/// Exit 1 and exactly one line, carrying every word of `words`.
pub fn one_line(out: &std::process::Output, words: &[&str]) {
    assert_eq!(out.status.code(), Some(1), "{}", text(out));
    let said = text(out);
    assert_eq!(said.lines().count(), 1, "{said}");
    for w in words {
        assert!(said.contains(w), "`{w}` in {said}");
    }
}
