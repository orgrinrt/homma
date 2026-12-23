//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A bare repository in the test's own directory as the remote of a save, clones of it, and
//! `homma save` run in one.

use std::path::{Path, PathBuf};

use homma_core::testing::set_hooks_path;

use super::{bin, git, git_in};

/// A bare repository in a directory of its own, and clones of it beside it.
pub struct Remote {
    pub dir: tempfile::TempDir,
}

impl Remote {
    /// A remote with nothing on it.
    pub fn empty() -> Self {
        let dir = tempfile::tempdir().unwrap();
        git_in(dir.path(), &[
            "init",
            "-q",
            "--bare",
            "-b",
            "main",
            "remote.git",
        ]);
        Self {
            dir,
        }
    }

    /// A remote whose `main` holds the file `seed`, of three lines.
    pub fn seeded() -> Self {
        let remote = Self::empty();
        let seed = remote.clone_named("seeding");
        write(&seed, "seed", "one\ntwo\nthree\n");
        committed(&seed, "seed", "feat: seed");
        git_in(&seed, &["push", "-q", "origin", "main"]);
        remote
    }

    pub fn git_dir(&self) -> PathBuf {
        self.dir.path().join("remote.git")
    }

    /// A clone whose own hooks run, whatever the machine names for every repository.
    pub fn clone_named(&self, name: &str) -> PathBuf {
        git_in(self.dir.path(), &["clone", "-q", "remote.git", name]);
        let clone = self.dir.path().join(name);
        self.settle(&clone);
        clone
    }

    /// Give `clone` who commits in it, and its own hooks, whatever the machine names for every
    /// repository.
    pub fn settle(&self, clone: &Path) {
        for (key, value) in [("user.email", "t@t"), ("user.name", "t"), ("commit.gpgsign", "false")]
        {
            git_in(clone, &["config", key, value]);
        }
        set_hooks_path(clone, ".git/hooks");
    }

    /// Have the remote show `main` and take no push to it, or take them again.
    pub fn refuse(&self, refuses: bool) {
        let how: &[&str] = if refuses {
            &["config", "receive.hideRefs", "refs/heads/main"]
        } else {
            &["config", "--unset", "receive.hideRefs"]
        };
        git_in(&self.git_dir(), how);
    }

    /// The commit `branch` is at on the remote, empty where it has none.
    pub fn tip(&self, branch: &str) -> String {
        said(&self.git_dir(), &[
            "for-each-ref",
            "--format=%(objectname)",
            &format!("refs/heads/{branch}"),
        ])
    }
}

pub fn write(root: &Path, path: &str, text: &str) {
    let file = root.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

pub fn read(root: &Path, path: &str) -> String {
    std::fs::read_to_string(root.join(path)).unwrap()
}

/// What git answers `args` with at `root`.
pub fn said(root: &Path, args: &[&str]) -> String {
    let out = git().arg("-C").arg(root).args(args).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8(out.stdout)
        .unwrap()
        .trim_end()
        .to_string()
}

pub fn head(root: &Path) -> String {
    said(root, &["rev-parse", "HEAD"])
}

/// `path` committed at `root`, and the commit.
pub fn committed(root: &Path, path: &str, subject: &str) -> String {
    git_in(root, &["add", path]);
    git_in(root, &["commit", "-q", "-m", subject]);
    head(root)
}

/// An executable hook `name` of the clone at `root`.
pub fn hook(root: &Path, name: &str, body: &str) {
    use std::os::unix::fs::PermissionsExt as _;
    let hooks = root.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let file = hooks.join(name);
    std::fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// A run's exit, and what it printed on each stream.
pub type Ran = (Option<i32>, String, String);

/// What `homma save` with `args` gave, called in `here`.
pub fn save(here: &Path, args: &[&str]) -> Ran {
    let out = bin()
        .current_dir(here)
        .arg("save")
        .args(args)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// That the save of `here` landed on `branch`: one line says it, and the remote and the clone are at
/// the commit it names.
pub fn landed(remote: &Remote, here: &Path, branch: &str, ran: &Ran) {
    assert_eq!((ran.0, ran.2.as_str()), (Some(0), ""), "{}", ran.1);
    let at = head(here);
    assert_eq!(
        remote.tip(branch),
        at,
        "the remote's branch is at the clone's head"
    );
    let line = format!("saved {} on origin/{branch}", &at[.. 12]);
    assert!(ran.1.starts_with(&line), "{}", ran.1);
    assert_eq!(ran.1.lines().count(), 1, "{}", ran.1);
}

/// That the save failed with nothing on standard output, and what it said.
pub fn failed(ran: Ran) -> String {
    assert_eq!((ran.0, ran.1.as_str()), (Some(1), ""), "{}", ran.2);
    ran.2
}

/// A commit of another clone that writes `path`, pushed to `main`.
pub fn theirs(remote: &Remote, path: &str, text: &str) -> String {
    let b = remote.clone_named("b");
    write(&b, path, text);
    let at = committed(&b, path, "feat: theirs");
    git_in(&b, &["push", "-q", "origin", "main"]);
    at
}

/// A repository whose own git directory is `.git` and has no working tree, so its hooks are where a
/// clone's are, holding what `remote` does, and a clone of it.
pub fn hooked(remote: &Remote) -> (PathBuf, PathBuf) {
    let root = remote.dir.path().join("hooked");
    git_in(remote.dir.path(), &[
        "clone",
        "-q",
        "--bare",
        "remote.git",
        "hooked/.git",
    ]);
    let hooks = root.join(".git/hooks");
    set_hooks_path(&root, hooks.to_str().unwrap());
    let a = remote.clone_named("a");
    git_in(&a, &[
        "remote",
        "set-url",
        "origin",
        root.join(".git").to_str().unwrap(),
    ]);
    (root, a)
}
