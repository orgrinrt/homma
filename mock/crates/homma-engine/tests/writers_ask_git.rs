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
    // The seat of the role `coordinator` is bound, so the generation has files to write.
    let bound = support::seats::seat(d.path(), Some("coordinator"), &["bind"]);
    assert!(bound.status.success(), "{}", text(&bound));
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

// Mutation: an ask that walks the directories above for a `.git` and takes the one it finds for a
// repository git does not read refuses a `local set` where git answers no repository: under a
// ceiling git was given over a repository, and below a `.git` that is no repository. Each fails the
// success of the write.
#[test]
fn a_tree_git_answers_is_in_no_repository_is_asked_nothing_below_a_ceiling_or_a_stray_git() {
    let outer = tempfile::tempdir().unwrap();
    run_git(outer.path(), &["init", "-q"]);
    let stray = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(stray.path().join(".git")).unwrap();
    for (top, ceiling) in [(outer.path(), true), (stray.path(), false)] {
        let ws = top.join("ws");
        put(&ws, "homma.toml", "[workspace]\nname = \"w\"\n");
        put(&ws, "homma.local.toml", "[instance]\nwork = \"kiosk\"\n");
        let mut cmd = bin();
        cmd.arg("--dir")
            .arg(&ws)
            .args(["local", "set", "instance.title", "a title"]);
        if ceiling {
            cmd.env("GIT_CEILING_DIRECTORIES", top);
        }
        let out = cmd.output().unwrap();
        assert!(out.status.success(), "ceiling {ceiling}: {}", text(&out));
        let after = std::fs::read_to_string(ws.join("homma.local.toml")).unwrap();
        assert!(after.contains("a title"), "ceiling {ceiling}: {after}");
    }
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

/// The clone at `root` given a line its git does not read, so every git run there fails for a cause
/// of git's own and not for want of a repository.
fn broken(root: &Path) {
    let config = root.join(".git/config");
    let mut text = std::fs::read_to_string(&config).unwrap();
    text.push_str("\n[a section git does not read\n");
    std::fs::write(config, text).unwrap();
}

/// The paths of the tree these writers write, as `listing` gives them: everything under `.claude/`
/// and the clone's own file. An identity's index and the corpora are no paths of the ask.
fn asked_paths(root: &Path) -> Vec<(String, Option<Vec<u8>>)> {
    let mut all = support::start::listing(&root.join(".claude"));
    all.push((
        "homma.local.toml".to_string(),
        std::fs::read(root.join("homma.local.toml")).ok(),
    ));
    all
}

// Mutation: an ask that takes any failure of git for a tree that is no work tree asks nothing and
// writes, which fails each refusal and each listing; the writers' line naming git's own failure is
// the second assertion of each. The place writer, run first, is refused before its own ask, at the
// read of the binding record under the clone's common directory: with its ask and its record's git
// directory both taking git's failure for nothing to ask, it still refuses, so its part holds the
// refusal and the tree left as it was, and no mutation of its ask alone is shown failing it.
#[test]
fn every_writer_refuses_where_git_fails_in_its_tree_for_a_cause_of_its_own() {
    // The place writer, under `homma surface write`, whose record of the local settings lies in the
    // tree's git directory and whose ask is the same one.
    let d = present();
    broken(d.path());
    let before = asked_paths(d.path());
    let out = over(d.path(), &["write"]);
    assert!(!out.status.success(), "the place writer: {}", text(&out));
    assert!(text(&out).contains("bad config"), "{}", text(&out));
    assert!(
        asked_paths(d.path()) == before,
        "the place writer wrote in the tree"
    );

    let d = workspace(IGNORED);
    broken(d.path());
    let before = asked_paths(d.path());
    let out = regen(d.path());
    assert!(!out.status.success(), "the regen: {}", text(&out));
    assert!(text(&out).contains("bad config"), "{}", text(&out));
    assert!(
        asked_paths(d.path()) == before,
        "the regen wrote in the tree"
    );

    let d = content(None);
    broken(d.path());
    let before = asked_paths(d.path());
    let out = bin()
        .arg("--config")
        .arg(d.path().join("homma.toml"))
        .args(["agents", "render"])
        .output()
        .unwrap();
    assert!(!out.status.success(), "the generation: {}", text(&out));
    assert!(text(&out).contains("bad config"), "{}", text(&out));
    assert!(
        asked_paths(d.path()) == before,
        "the generation wrote in the tree"
    );

    let d = tempfile::tempdir().unwrap();
    run_git(d.path(), &["init", "-q"]);
    put(d.path(), "homma.toml", "[workspace]\nname = \"w\"\n");
    put(d.path(), ".gitignore", "/homma.local.toml\n");
    put(
        d.path(),
        "homma.local.toml",
        "[instance]\nwork = \"kiosk\"\n",
    );
    broken(d.path());
    let before = asked_paths(d.path());
    let out = local_set(d.path());
    assert!(!out.status.success(), "`local set`: {}", text(&out));
    assert!(text(&out).contains("bad config"), "{}", text(&out));
    assert!(
        asked_paths(d.path()) == before,
        "`local set` wrote in the tree"
    );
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

// Mutation: a regen that asks of each wrapper as it writes it leaves the first member's wrapper
// written and its own stale wrapper taken away when the second member's wrapper is refused, which
// fails the equal listings; one that rewrites the local file first fails the equal bytes.
#[test]
fn a_refused_later_wrapper_leaves_no_wrapper_written_none_taken_away_and_the_local_file() {
    let d = workspace("/.claude/settings.local.json\n/.claude/hooks/acre--*\n");
    let second = d.path().join("birch");
    std::fs::create_dir_all(&second).unwrap();
    run_git(&second, &["init", "-q"]);
    put(&second, ".claude/hooks/guard.sh", "#!/bin/sh\nexit 0\n");
    std::fs::set_permissions(
        second.join(".claude/hooks/guard.sh"),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .unwrap();
    put(
        &second,
        ".claude/settings.json",
        r#"{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":".claude/hooks/guard.sh"}]}]}}"#,
    );
    // A wrapper of the first member's that no hook gives any more, which a regen takes away, and a
    // local file with a key of the person's own.
    put(
        d.path(),
        ".claude/hooks/acre--gone.sh",
        "#!/bin/sh\n# written by `homma agent regen`\nexit 0\n",
    );
    put(d.path(), ".claude/settings.local.json", "{\"mine\":true}\n");
    let before = support::start::listing(&d.path().join(".claude"));
    let out = regen(d.path());
    refused(&out, ".claude/hooks/birch--guard.sh");
    let after = support::start::listing(&d.path().join(".claude"));
    let names =
        |l: &[(String, Option<Vec<u8>>)]| l.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>();
    assert_eq!(names(&after), names(&before));
    assert!(
        after == before,
        "a file under `.claude` changed in its bytes"
    );
}
