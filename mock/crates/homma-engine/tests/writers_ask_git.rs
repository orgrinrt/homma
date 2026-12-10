//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Every writer of a path in a tree asks git of it before it writes, and refuses a path git does
//! not ignore with one line: the place writer, the generation by class, the regen's wrappers and
//! local file and `homma local set`. Each test runs the binary over a git work tree whose ignore
//! file is changed to leave the path out, and reads what the refusal left in the tree.

mod support;

use std::path::Path;

use support::bin;
use support::seats::{IGNORED, content, put, run_git, text};
use support::surface::{over, present};

/// The tree's ignore file given `lines`, committed.
fn ignoring(root: &Path, lines: &str) {
    put(root, ".gitignore", lines);
    run_git(root, &["add", ".gitignore"]);
    run_git(root, &["commit", "-qm", "the ignore file"]);
}

/// `homma surface write` over `root`, refused: its exit and the words naming `path`.
fn refused(out: &std::process::Output, path: &str) {
    assert!(!out.status.success(), "{}", text(out));
    assert!(
        text(out).contains(&format!("{path} is not ignored in this tree")),
        "{}",
        text(out)
    );
}

// Mutation: a place writer that writes before it asks leaves the local settings file in the tree,
// which fails the second assertion; one that asks nothing fails the first.
#[test]
fn the_place_writer_refuses_a_path_git_does_not_ignore() {
    let d = present();
    ignoring(d.path(), "/homma.local.toml\n");
    let out = over(d.path(), &["write"]);
    refused(&out, ".claude/settings.local.json");
    assert!(!d.path().join(".claude/settings.local.json").exists());
}

// Mutation: a generation that renders and writes before it asks leaves the agents directory made,
// which fails the second assertion.
#[test]
fn the_generation_refuses_a_path_git_does_not_ignore() {
    let d = content(None);
    ignoring(d.path(), "/homma.local.toml\n");
    let out = bin()
        .arg("--config")
        .arg(d.path().join("homma.toml"))
        .args(["agents", "render"])
        .output()
        .unwrap();
    refused(&out, ".claude/agents/coordinating.md");
    assert!(!d.path().join(".claude/agents").exists());
}

/// A workspace that is a git work tree holding one member with one hook, its ignore file `lines`.
fn workspace(lines: &str) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    run_git(d.path(), &["init", "-q"]);
    put(d.path(), ".gitignore", lines);
    put(d.path(), "homma.toml", &support::minimal_config_toml());
    let repo = d.path().join("acre");
    std::fs::create_dir_all(&repo).unwrap();
    run_git(&repo, &["init", "-q"]);
    put(&repo, ".claude/hooks/guard.sh", "#!/bin/sh\nexit 0\n");
    std::fs::set_permissions(
        repo.join(".claude/hooks/guard.sh"),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .unwrap();
    put(
        &repo,
        ".claude/settings.json",
        r#"{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":".claude/hooks/guard.sh"}]}]}}"#,
    );
    d
}

/// `homma agent regen` over `root`, the stages that write the wrappers and the local file.
fn regen(root: &Path) -> std::process::Output {
    bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["agent", "regen", "--skip-configs", "--skip-surfaces", "--skip-cargo-mock"])
        .env("CLAUDE_CONFIG_DIR", root.join("host-config"))
        .output()
        .unwrap()
}

// Mutation: a regen that writes the wrappers before it asks of the local file leaves a wrapper in
// the tree, which fails the second assertion.
#[test]
fn the_regen_refuses_a_local_file_git_does_not_ignore() {
    let d = workspace("/.claude/hooks/\n");
    let out = regen(d.path());
    refused(&out, ".claude/settings.local.json");
    assert!(!d.path().join(".claude/hooks").exists());
}

// Mutation: a regen that asks nothing of a wrapper writes it, which fails the second assertion.
#[test]
fn the_regen_refuses_a_wrapper_git_does_not_ignore() {
    let d = workspace("/.claude/settings.local.json\n");
    let out = regen(d.path());
    refused(&out, ".claude/hooks/acre--guard.sh");
    assert!(!d.path().join(".claude/hooks/acre--guard.sh").exists());
}

// Mutation: a regen that asks of a path git ignores refuses the run, which fails here.
#[test]
fn the_regen_writes_where_git_ignores_every_path() {
    let d = workspace(IGNORED);
    let out = regen(d.path());
    assert!(out.status.success(), "{}", text(&out));
    assert!(d.path().join(".claude/hooks/acre--guard.sh").is_file());
}

/// A content repository's `homma.local.toml`, no ignore file naming it, and `homma local set`
/// over it.
fn local_set(root: &Path) -> std::process::Output {
    bin()
        .arg("--dir")
        .arg(root)
        .args(["local", "set", "instance.title", "a title"])
        .output()
        .unwrap()
}

// Mutation: a `local set` that writes before it asks changes the file, which fails the second
// assertion.
#[test]
fn local_set_refuses_a_path_git_does_not_ignore() {
    let d = tempfile::tempdir().unwrap();
    run_git(d.path(), &["init", "-q"]);
    put(d.path(), "homma.toml", "[workspace]\nname = \"w\"\n");
    put(
        d.path(),
        "homma.local.toml",
        "[instance]\nwork = \"kiosk\"\n",
    );
    let out = local_set(d.path());
    refused(&out, "homma.local.toml");
    assert_eq!(
        std::fs::read_to_string(d.path().join("homma.local.toml")).unwrap(),
        "[instance]\nwork = \"kiosk\"\n"
    );
}

// Mutation: a `local set` that asks where there is no work tree refuses a tree git knows nothing
// of, which fails here.
#[test]
fn a_tree_that_is_no_work_tree_is_asked_nothing() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "homma.toml", "[workspace]\nname = \"w\"\n");
    put(
        d.path(),
        "homma.local.toml",
        "[instance]\nwork = \"kiosk\"\n",
    );
    let out = local_set(d.path());
    assert!(out.status.success(), "{}", text(&out));
    let after = std::fs::read_to_string(d.path().join("homma.local.toml")).unwrap();
    assert!(after.contains("a title"), "{after}");
}

// Mutation: a writer that reads the index over, answering a tracked path by the pattern that names
// it, writes the tracked file, which fails the assertion that it is refused and unchanged.
#[test]
fn a_tracked_path_is_never_written() {
    let d = present();
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    let file = d.path().join(".claude/settings.local.json");
    run_git(d.path(), &["add", "-f", ".claude/settings.local.json"]);
    let before = std::fs::read(&file).unwrap();
    let out = over(d.path(), &["write"]);
    refused(&out, ".claude/settings.local.json");
    assert_eq!(std::fs::read(&file).unwrap(), before);
}

// Mutation: an answer kept from the first write, as the record's entry, lets the write through
// once its ignore line is gone, which fails the refusal.
#[test]
fn an_ignore_line_taken_out_refuses_the_next_write() {
    let d = present();
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    let file = d.path().join(".claude/settings.local.json");
    let before = std::fs::read(&file).unwrap();
    ignoring(
        d.path(),
        "/.claude/agents/\n/.claude/hooks/\n/homma.local.toml\n",
    );
    let out = over(d.path(), &["write"]);
    refused(&out, ".claude/settings.local.json");
    assert_eq!(std::fs::read(&file).unwrap(), before);
}

// Mutation: an ask that reads only the tree's own ignore files refuses the main tree and the
// linked worktree whose paths the clone's exclude file names.
#[test]
fn the_clone_s_exclude_file_answers_for_every_tree() {
    let d = present();
    ignoring(d.path(), "");
    std::fs::create_dir_all(d.path().join(".git/info")).unwrap();
    std::fs::write(d.path().join(".git/info/exclude"), IGNORED).unwrap();
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    let parent = tempfile::tempdir().unwrap();
    let linked = parent.path().join("linked");
    run_git(d.path(), &[
        "worktree",
        "add",
        "-q",
        "-b",
        "linked",
        linked.to_str().unwrap(),
    ]);
    let out = over(&linked, &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(linked.join(".claude/settings.local.json").is_file());
}
