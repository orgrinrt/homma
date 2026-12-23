//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A repository of the test's own with a change made in it, and lines of `homma` run there.

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use homma_core::testing::set_hooks_path;

use super::remote::{Ran, head, said, write};
use super::{bin, git_in, minimal_config_toml};

/// A run's exit, and what it printed on each stream.
pub fn ran(out: std::process::Output) -> Ran {
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// What `line` gave, typed in `here` into a shell that finds the engine as `homma`.
pub fn typed(here: &Path, line: &str) -> Ran {
    let bin_dir = tempfile::tempdir().unwrap();
    symlink(
        assert_cmd::cargo::cargo_bin("homma-engine"),
        bin_dir.path().join("homma"),
    )
    .unwrap();
    let path = std::env::join_paths(
        std::iter::once(bin_dir.path().to_path_buf())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    ran(std::process::Command::new("bash")
        .args(["--noprofile", "--norc", "-c", line])
        .current_dir(here)
        .env("PATH", path)
        .output()
        .unwrap())
}

/// `line` with its newline, `n` times, each with its number before it.
pub fn lines(line: &str, n: usize) -> String {
    (1 ..= n).map(|at| format!("{at} {line}\n")).collect()
}

/// A repository on the branch `main` whose first commit holds a manifest.
pub struct Repo {
    pub dir:  tempfile::TempDir,
    pub root: PathBuf,
}

impl Repo {
    /// One whose answers are cut at `cap` bytes, with `more` below that in the manifest.
    pub fn with(cap: usize, more: &str) -> Self {
        let repo = Self::bare();
        let manifest = format!(
            "{}\n[more]\ncap_bytes = {cap}\n{more}",
            minimal_config_toml()
        );
        repo.commit(&[("homma.toml", &manifest)]);
        repo
    }

    pub fn new(cap: usize) -> Self {
        Self::with(cap, "")
    }

    /// One with no commit and no manifest.
    pub fn bare() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("repo");
        git_in(dir.path(), &["init", "-q", "-b", "main", "repo"]);
        for (key, value) in [("user.email", "t@t"), ("user.name", "t"), ("commit.gpgsign", "false")]
        {
            git_in(&root, &["config", key, value]);
        }
        set_hooks_path(&root, ".git/hooks");
        Self {
            dir,
            root,
        }
    }

    pub fn git(&self, args: &[&str]) -> String {
        said(&self.root, args)
    }

    pub fn write(&self, path: &str, text: &str) {
        write(&self.root, path, text);
    }

    /// `files` written, all there is staged, and the commit.
    pub fn commit(&self, files: &[(&str, &str)]) -> String {
        for (path, text) in files {
            self.write(path, text);
        }
        git_in(&self.root, &["add", "--all"]);
        git_in(&self.root, &["commit", "-q", "-m", "feat: a change"]);
        head(&self.root)
    }

    /// What `homma diff` with `args` gave, called at the top.
    pub fn diff(&self, args: &[&str]) -> Ran {
        diff_in(&self.root, args)
    }

    /// What it printed, having ended well and said nothing on standard error.
    pub fn printed(&self, args: &[&str]) -> String {
        let (code, out, err) = self.diff(args);
        assert_eq!((code, err.as_str()), (Some(0), ""), "{args:?}: {out}");
        out
    }

    /// What it said, having ended with `code` and printed nothing.
    pub fn refused(&self, code: i32, args: &[&str]) -> String {
        let (ended, out, err) = self.diff(args);
        assert_eq!((ended, out.as_str()), (Some(code), ""), "{args:?}: {err}");
        // a call that could not run is told by the program, one that ran and refused by the verb
        let by = if code == 1 { "homma: " } else { "" };
        assert!(!err.is_empty() && err.starts_with(by), "{args:?}: {err}");
        err
    }
}

/// What `homma diff` with `args` gave, called in `here`.
pub fn diff_in(here: &Path, args: &[&str]) -> Ran {
    ran(bin()
        .current_dir(here)
        .arg("diff")
        .args(args)
        .output()
        .unwrap())
}

/// The line `out` offers for what it `gives`.
pub fn offered<'a>(out: &'a str, gives: &str) -> Option<&'a str> {
    out.lines()
        .find_map(|line| line.strip_prefix(gives)?.strip_prefix(": "))
}

pub const ONE_HUNK: &str = "one hunk by its place, the largest";
pub const WHOLE: &str = "the whole patch";
pub const ABSTRACT: &str = "an abstract of it";

/// The patch git prints for `args`, as the verb asks for it.
pub fn of_git(repo: &Repo, args: &[&str]) -> String {
    let args: Vec<&str> = ["diff", "--abbrev=12"]
        .iter()
        .chain(args)
        .copied()
        .collect();
    repo.git(&args) + "\n"
}
