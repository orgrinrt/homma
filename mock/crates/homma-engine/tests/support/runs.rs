//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Runs of the steps beside each other: steps that mark when they begin and end, the trees of one
//! clone, the locks a test holds as a start would, and the processes of the steps a test counts.

use std::path::{Path, PathBuf};

use super::seats::run_git;
use super::start::{run_in, said};
use super::steps::step;

/// A step that writes `begin:<id>` on a line of `marks` under the root as it begins and
/// `end:<id>` as it ends, waiting between the two for a file `go` under the root where `waits`.
pub fn bracketed(id: &str, waits: bool, fields: &str) -> (String, String) {
    let hold = if waits {
        "until [ -e go ] || [ ! -e .git/HEAD ]; do sleep 0.02; done; "
    } else {
        ""
    };
    step(
        id,
        &["sh", "-c", &format!("echo begin:{id} >> marks; {hold}echo end:{id} >> marks")],
        fields,
    )
}

/// The lines of `marks` under `root`, in order.
pub fn sequence(root: &Path) -> Vec<String> {
    std::fs::read_to_string(root.join("marks"))
        .map(|t| t.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

/// Whether no `begin` of `marks` follows another without an `end` between them: no two steps ran
/// at once.
pub fn one_at_a_time(marks: &[String]) -> bool {
    let mut open = false;
    for mark in marks {
        if mark.starts_with("begin:") {
            if open {
                return false;
            }
            open = true;
        } else if mark.starts_with("end:") {
            open = false;
        }
    }
    true
}

/// The ids the marks say began, in order.
pub fn begun(marks: &[String]) -> Vec<String> {
    marks
        .iter()
        .filter_map(|m| m.strip_prefix("begin:").map(str::to_string))
        .collect()
}

/// A linked worktree of the clone at `root`, cut at `parent/name` on a branch of that name.
pub fn worktree(root: &Path, parent: &Path, name: &str) -> PathBuf {
    let tree = parent.join(name);
    run_git(root, &[
        "worktree",
        "add",
        "-q",
        "-b",
        name,
        tree.to_str().unwrap(),
    ]);
    tree
}

/// The git directory of the tree at `tree`, as git names it.
pub fn git_dir(tree: &Path) -> PathBuf {
    PathBuf::from(run_git(tree, &["rev-parse", "--absolute-git-dir"]).trim())
}

/// A start of `source` made from `tree` of the clone at `root`, as the host runs it.
pub fn start_in(root: &Path, tree: &Path, source: &str) -> std::process::Output {
    run_in(
        root,
        tree,
        None,
        &[],
        &format!("{{\"source\":\"{source}\"}}"),
        &[],
    )
}

/// `homma start <args>` made from `tree` of the clone at `root`, its input holding nothing.
pub fn verb_in(root: &Path, tree: &Path, args: &[&str]) -> std::process::Output {
    run_in(root, tree, None, args, "", &[])
}

/// The system's lock on the file at `path` taken and held as a start would hold it, the file made
/// where it is not there.
pub fn hold(path: &Path) -> std::fs::File {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .unwrap();
    file.lock().unwrap();
    file
}

/// Whether the lock on the file at `path` is held by someone, tried from a descriptor of its own.
pub fn locked(path: &Path) -> bool {
    let file = std::fs::File::open(path).unwrap();
    matches!(file.try_lock(), Err(std::fs::TryLockError::WouldBlock))
}

/// The tree's run, queue and start locks and the clone's run lock, for the clone at `root`.
pub fn lock_files(root: &Path) -> [PathBuf; 4] {
    let homma = root.join(".git/homma");
    [
        homma.join("start-run.lock"),
        homma.join("start-queue.lock"),
        homma.join("start-start.lock"),
        homma.join("start-clone-run.lock"),
    ]
}

/// The processes of the steps of the clone at `root` alive now: each process whose arguments hold
/// `start` and `run` and a path through the clone's directory, whose name no other fixture has,
/// read off `/proc`.
#[cfg(target_os = "linux")]
pub fn processes_of_steps(root: &Path) -> usize {
    let name = root.file_name().unwrap().to_string_lossy().into_owned();
    std::fs::read_dir("/proc")
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().parse::<u32>().is_ok())
        .filter(|e| {
            let Ok(cmd) = std::fs::read(e.path().join("cmdline")) else {
                return false;
            };
            let args: Vec<String> = cmd
                .split(|b| *b == 0)
                .map(|a| String::from_utf8_lossy(a).into_owned())
                .collect();
            let alive = std::fs::read_to_string(e.path().join("stat"))
                .ok()
                .and_then(|s| {
                    s.rsplit(')')
                        .next()
                        .map(|r| !r.trim_start().starts_with('Z'))
                })
                .unwrap_or(false);
            alive
                && args.iter().any(|a| a.contains(&name))
                && args.windows(2).any(|w| w[0] == "start" && w[1] == "run")
        })
        .count()
}

/// Asserts `out` exited 0, naming what it said where it did not.
pub fn passed(out: &std::process::Output) {
    assert_eq!(out.status.code(), Some(0), "{}", said(out));
}
