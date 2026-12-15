//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! One repair a line: each line `held` prints in a state with a repair ends on exactly one command
//! of the two forms, `homma start --dir <root>` or `homma start wait --dir <root>`, `<root>` the
//! workspace directory as it lies in the judged tree, and a line of a state with no repair says
//! that none passes. Every run sets or unsets the variable of the project directory for its child
//! process alone.

mod support;

use std::path::{Path, PathBuf};

use support::bin;
use support::runs::{hold, lock_files, passed, start_in, verb_in, worktree};
use support::seats::{put, run_git, text};
use support::start::{at, environment, run_in, said};
use support::steps::{ROLE, held, marks, step, wait, waits_for_go, with_own};

/// The two forms a repair takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Start,
    Wait,
}

/// The line `held` said, held with exit 2 as one line.
fn said_line(out: &std::process::Output) -> String {
    assert_eq!(out.status.code(), Some(2), "{}", said(out));
    let line = text(out);
    assert_eq!(line.trim_end().lines().count(), 1, "one line: {line}");
    line.trim_end().to_string()
}

/// Asserts `line` ends on exactly one command, `act` with `--dir` naming `root`, and returns it.
fn ends_on(line: &str, act: Act, root: &Path) -> String {
    let want = match act {
        Act::Start => format!("homma start --dir {}", root.display()),
        Act::Wait => format!("homma start wait --dir {}", root.display()),
    };
    assert!(line.ends_with(&format!("`{want}`")), "{line}");
    assert_eq!(
        line.matches("`homma start").count(),
        1,
        "one command only: {line}"
    );
    want
}

/// The fixture whose seat runs `own`, and a start of it that has not run.
fn fixture(own: &[(String, String)]) -> tempfile::TempDir {
    with_own(own)
}

// Mutation: a line that names `homma start` with no `--dir`, or a root of the clone's main tree
// where the judged tree is the worktree, fails the match of the command; a line that ends on more
// than one command, or on none, fails the count or the ending.
#[test]
fn each_state_held_holds_in_ends_its_line_on_one_repair_naming_the_judged_trees_workspace() {
    // No start ran: the repair is a start, in the tree the line was said for.
    let d = fixture(&[marks("a", "")]);
    let root = d.path();
    let line = said_line(&held(root));
    assert!(line.contains("no start ran"), "{line}");
    ends_on(&line, Act::Start, root);
    // The same state in a linked worktree of the clone: the workspace directory as it lies there.
    let parent = tempfile::tempdir().unwrap();
    let other = worktree(root, parent.path(), "other");
    let line = said_line(&verb_in(root, &other, &["held"]));
    ends_on(&line, Act::Start, &other);
    // A start refused at the config.
    let d = fixture(&[marks("a", "")]);
    put(d.path(), "homma.local.toml", "[session\n");
    assert_eq!(at(d.path(), "startup").status.code(), Some(1));
    let line = said_line(&held(d.path()));
    assert!(line.contains("refused at the config"), "{line}");
    ends_on(&line, Act::Start, d.path());
    // A start refused at the surface.
    let d = fixture(&[marks("a", "")]);
    put(d.path(), "host-config/settings.json", "{ this is not json");
    assert_eq!(at(d.path(), "startup").status.code(), Some(1));
    let line = said_line(&held(d.path()));
    assert!(line.contains("refused at the surface"), "{line}");
    ends_on(&line, Act::Start, d.path());
    // A step that failed.
    let d = fixture(&[step("a_broken", &["sh", "-c", "exit 1"], "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(1));
    let line = said_line(&held(d.path()));
    assert!(line.contains("`a_broken`"), "{line}");
    ends_on(&line, Act::Start, d.path());
    // A start that stopped.
    let d = fixture(&[step("a", &["sh", "-c", "echo halt here; exit 2"], "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(2));
    let line = said_line(&held(d.path()));
    assert!(line.contains("halt here"), "{line}");
    ends_on(&line, Act::Start, d.path());
    // A step that runs, and a start's own part: the repair is a wait.
    let d = fixture(&[waits_for_go("a", "")]);
    let root = d.path();
    passed(&start_in(root, root, "startup"));
    let line = said_line(&held(root));
    ends_on(&line, Act::Wait, root);
    std::fs::write(root.join("go"), "").unwrap();
    passed(&verb_in(root, root, &["wait"]));
    let lock = hold(&lock_files(root)[2]);
    let line = said_line(&held(root));
    assert!(line.contains("own part runs"), "{line}");
    ends_on(&line, Act::Wait, root);
    drop(lock);
}

// Mutation: a line made for the tree the verb ran in and not for the one it judged names the wrong
// root; a repair that is not run with `--dir` starts the tree of the working directory, which leaves
// the tree `held` judged held.
#[test]
fn the_repair_starts_and_waits_in_the_tree_held_judged_from_another_tree_and_from_outside_any() {
    let d = fixture(&[marks("a", "")]);
    let root = d.path();
    passed(&start_in(root, root, "startup"));
    passed(&verb_in(root, root, &["wait"]));
    let parent = tempfile::tempdir().unwrap();
    let first = worktree(root, parent.path(), "first");
    let second = worktree(root, parent.path(), "second");
    let outside = tempfile::tempdir().unwrap();
    let run = |repair: &str, cwd: &Path| {
        let mut cmd = bin();
        cmd.args(repair.split(' ').skip(1))
            .current_dir(cwd)
            .env_remove("CLAUDE_PROJECT_DIR")
            .write_stdin("");
        for (name, value) in environment(root, &[]) {
            match value {
                Some(value) => cmd.env(name, value),
                None => cmd.env_remove(name),
            };
        }
        cmd.output().unwrap()
    };
    // From a working directory in another tree.
    let line = said_line(&verb_in(root, &first, &["held"]));
    let repair = ends_on(&line, Act::Start, &first);
    passed(&run(&repair, root));
    passed(&verb_in(root, &first, &["wait"]));
    assert_eq!(verb_in(root, &first, &["held"]).status.code(), Some(0));
    // From outside any tree.
    let line = said_line(&verb_in(root, &second, &["held"]));
    let repair = ends_on(&line, Act::Start, &second);
    passed(&run(&repair, outside.path()));
    passed(&verb_in(root, &second, &["wait"]));
    assert_eq!(verb_in(root, &second, &["held"]).status.code(), Some(0));
    // A wait: the steps of a tree run, and the repair waits from outside any tree.
    let d = fixture(&[waits_for_go("a", "")]);
    let root = d.path();
    passed(&start_in(root, root, "startup"));
    let line = said_line(&held(root));
    let repair = ends_on(&line, Act::Wait, root);
    std::fs::write(root.join("go"), "").unwrap();
    passed(&run(&repair, outside.path()));
    assert_eq!(held(root).status.code(), Some(0));
}

/// A repository named `name` under a temporary directory, holding a minimal manifest, and the line
/// `held` says in it.
fn line_in_repository_named(name: &str) -> (tempfile::TempDir, String) {
    let outer = tempfile::tempdir().unwrap();
    let ws = outer.path().join(name);
    put(&ws, "homma.toml", "[workspace]\nname = \"w\"\n");
    run_git(&ws, &["init", "-q"]);
    run_git(&ws, &["add", "homma.toml"]);
    run_git(&ws, &["commit", "-q", "-m", "a manifest"]);
    let out = bin()
        .arg("--config")
        .arg(ws.join("homma.toml"))
        .args(["start", "held"])
        .current_dir(&ws)
        .env_remove("CLAUDE_PROJECT_DIR")
        .env("CLAUDE_CONFIG_DIR", ws.join("host-config"))
        .write_stdin("")
        .output()
        .unwrap();
    let line = said_line(&out);
    (outer, line)
}

// Mutation: a root written into the command whatever its characters would need quoting by a space
// or a quote, which the call it must equal byte for byte could not carry, and fails the assertion
// that no command is named; the control is a plain root, named.
#[test]
fn a_root_holding_a_space_or_a_quote_gets_the_line_that_no_repair_passes() {
    for name in ["a space", "it's", "a\"quote"] {
        let (_outer, line) = line_in_repository_named(name);
        assert!(line.starts_with("the calls are held:"), "{line}");
        assert!(line.contains("no start ran"), "{name}: {line}");
        assert!(line.ends_with("no repair passes"), "{name}: {line}");
        assert!(!line.contains("--dir"), "{name}: {line}");
    }
    let (outer, line) = line_in_repository_named("plain");
    ends_on(&line, Act::Start, &outer.path().join("plain"));
}

/// The fixture started in its main tree and a linked worktree of it, which holds no record.
fn main_and_linked() -> (tempfile::TempDir, tempfile::TempDir, PathBuf) {
    let d = fixture(&[marks("a", "")]);
    passed(&start_in(d.path(), d.path(), "startup"));
    passed(&verb_in(d.path(), d.path(), &["wait"]));
    let parent = tempfile::tempdir().unwrap();
    let linked = worktree(d.path(), parent.path(), "linked");
    (d, parent, linked)
}

// Mutation: a state with no repair that names a command alone, with the words that none passes
// left out, fails the first three; a no-tree line that names `homma start` fails the last two.
#[test]
fn no_repair_passes_where_it_would_loop_wait_on_a_person_or_have_no_tree_to_name() {
    // A clone bound again from another tree: the act is named, and no repair passes.
    let (d, _parent, linked) = main_and_linked();
    let out = run_in(d.path(), &linked, None, &[], "{\"source\":\"startup\"}", &[
        (ROLE, "reviewer"),
    ]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    let line = said_line(&held(d.path()));
    assert!(line.contains("bound again"), "{line}");
    assert!(
        line.contains(&format!("`homma start --dir {}`", d.path().display())),
        "{line}"
    );
    assert!(line.ends_with("no repair passes"), "{line}");
    // Steps that wait on a prompt: the verb a person sends, and no repair passes.
    let d = fixture(&[marks("a", ""), marks("b", "prompt = true")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(3));
    let line = said_line(&held(d.path()));
    assert!(line.contains("`homma start prompt --text`"), "{line}");
    assert!(line.ends_with("no repair passes"), "{line}");
    assert!(!line.contains("--dir"), "{line}");
    // A project variable naming no directory: there is no tree to name.
    let d = fixture(&[marks("a", "")]);
    passed(&start_in(d.path(), d.path(), "startup"));
    passed(&verb_in(d.path(), d.path(), &["wait"]));
    let gone = d.path().join("gone");
    let out = run_in(d.path(), d.path(), Some(&gone), &["held"], "", &[]);
    let line = said_line(&out);
    assert!(line.contains("until the host names a directory"), "{line}");
    assert!(line.ends_with("no repair passes"), "{line}");
    assert!(!line.contains("homma start"), "{line}");
    // Git unable to say which tree: the line says what holds the calls and that no repair passes.
    let config = d.path().join(".git/config");
    let mut body = std::fs::read_to_string(&config).unwrap();
    body.push_str("\n[a section git does not read\n");
    std::fs::write(config, body).unwrap();
    let line = said_line(&held(d.path()));
    assert!(line.contains("bad config"), "{line}");
    assert!(line.ends_with("no repair passes"), "{line}");
    assert!(!line.contains("homma start"), "{line}");
}

// Mutation: a line of a removal that runs ending on a start, or one of a removal that failed ending
// on a wait, fails the match of the command, which is the repair of a step in the same state; a
// line that names no repair fails the ending. Each runs in a sandbox whose roots lie under it.
#[cfg(target_os = "linux")]
#[test]
fn each_removal_state_held_holds_in_ends_its_line_on_the_repair_of_a_step_in_that_state() {
    use support::removals::{Sandbox, plant, removal};
    // A removal that failed: the repair is a start.
    let sandbox = Sandbox::new();
    let roots = sandbox.base.join("roots");
    let clone = roots.join("clone");
    plant(&clone.join(".git/HEAD"), "ref: refs/heads/dev\n");
    let row = removal("clone", &[clone.to_str().unwrap()]);
    sandbox.given(&[&roots], "", &["clone"], &[row]);
    assert_eq!(sandbox.bind_and_wait().status.code(), Some(1));
    let line = said_line(&sandbox.held());
    assert!(line.contains("the removal `clone` failed"), "{line}");
    ends_on(&line, Act::Start, &sandbox.repo);
    // A removal that runs: the repair is a wait.
    let sandbox = Sandbox::new();
    let roots = sandbox.base.join("roots");
    std::fs::create_dir_all(&roots).unwrap();
    let row = removal("tidy", &[roots.join("absent.txt").to_str().unwrap()]);
    sandbox.given(&[&roots], "", &["tidy"], &[row]);
    assert_eq!(sandbox.bind_and_wait().status.code(), Some(0));
    sandbox.removal_running("tidy");
    let lock = hold(&sandbox.run_lock());
    let line = said_line(&sandbox.held());
    assert!(line.contains("the removal `tidy` runs"), "{line}");
    ends_on(&line, Act::Wait, &sandbox.repo);
    drop(lock);
}
