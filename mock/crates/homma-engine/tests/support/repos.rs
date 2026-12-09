//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The repositories a seat needs, in a fixture: remotes made under a temporary directory so no
//! test reaches a network, `repository` rows over them, and a seat whose classes read and push.

use std::path::{Path, PathBuf};

use super::seats::{put, run_git};
use super::start::content;
use super::surface::edit;

/// The text a start prints for how a host attaches a repository.
pub const ATTACH: &str = "attach it with the host's own repository tool";

/// The table of the plain start tests with `attach` set.
pub fn table() -> String {
    format!("{}attach = \"{ATTACH}\"\n", super::start::TABLE)
}

/// A remote made under a temporary directory: a repository whose default branch is `trunk`, holding
/// `commits` commits and a second branch, `other`, at the first of them.
pub struct Remote {
    _dir:     tempfile::TempDir,
    /// Where it lies, the address a row names it by.
    pub path: PathBuf,
}

/// A remote of the name `name`, so that a row naming no directory has the name before `.git`.
pub fn remote(name: &str, commits: usize) -> Remote {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(format!("{name}.git"));
    std::fs::create_dir_all(&path).unwrap();
    run_git(&path, &["init", "-q", "-b", "trunk"]);
    for n in 1 ..= commits {
        put(&path, "file", &format!("{n}\n"));
        run_git(&path, &["add", "file"]);
        run_git(&path, &["commit", "-q", "-m", &format!("commit {n}")]);
        if n == 1 {
            run_git(&path, &["branch", "other"]);
        }
    }
    Remote {
        _dir: dir,
        path,
    }
}

/// An address no repository lies at.
pub fn gone() -> PathBuf {
    std::env::temp_dir().join("a-remote-that-is-not-there.git")
}

/// A `repository` row of `id` at `remote`, in the directory `directory` where one is given.
pub fn repository(id: &str, remote: &Path, directory: Option<&str>) -> String {
    let directory = directory.map_or_else(String::new, |d| format!("directory = \"{d}\"\n"));
    format!(
        "\n[[repository]]\nid = \"{id}\"\ndescription = \"d\"\nremote = \"{}\"\n{directory}",
        remote.display()
    )
}

/// The fixture committed under `table` with `rows` and one class for each of `classes`, an id and
/// the fields it gives, all of them in the seat `builder_seat`.
pub fn fixture(table: &str, rows: &str, classes: &[(&str, &str)]) -> tempfile::TempDir {
    let mut all = rows.to_string();
    let mut ids = String::new();
    for (id, fields) in classes {
        all.push_str(&format!(
            "\n[[seat_class]]\nid = \"{id}\"\ndescription = \"d\"\n{fields}\n"
        ));
        ids.push_str(&format!(", \"{id}\""));
    }
    let d = content(table, &all);
    edit(
        d.path(),
        "registry/classes.toml",
        "classes = [\"building\", \"reading\"]",
        &format!("classes = [\"building\", \"reading\"{ids}]"),
    );
    run_git(d.path(), &["commit", "-qam", "the repositories"]);
    d
}

/// A clone of the remote at `from` made at `root/directory` by the test, as an earlier start or a
/// person left it.
pub fn cloned(root: &Path, from: &Path, directory: &str) {
    run_git(root, &["clone", "-q", &from.to_string_lossy(), directory]);
}

/// The clone of `directory` under `root`: the branch checked out, the number of commits in its
/// history and the address of its `origin`; none where no clone stands there.
pub fn state(root: &Path, directory: &str) -> Option<(String, usize, String)> {
    let at = root.join(directory);
    if !at.join(".git").exists() {
        return None;
    }
    let branch = run_git(&at, &["rev-parse", "--abbrev-ref", "HEAD"]);
    let count = run_git(&at, &["rev-list", "--count", "HEAD"]);
    let origin = run_git(&at, &["remote", "get-url", "origin"]);
    Some((
        branch.trim().to_string(),
        count.trim().parse().unwrap(),
        origin.trim().to_string(),
    ))
}

/// The clone's own file naming `repos` under `[instance]`.
pub fn instance_repos(root: &Path, repos: &[&str]) {
    let list: Vec<String> = repos.iter().map(|r| format!("{r:?}")).collect();
    put(
        root,
        "homma.local.toml",
        &format!("[instance]\nwork = \"w\"\nrepos = [{}]\n", list.join(", ")),
    );
}
