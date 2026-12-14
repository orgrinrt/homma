//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start's removals, each run by a copy of the built engine in a sandbox of its own: a temporary
//! directory holding the copy, its home, its configuration directory and its search path, and the
//! content repository and the roots a removal may reach beside them. Every root and every path a
//! removal names lies under the sandbox, asserted before the start runs.

#![cfg(target_os = "linux")]

mod support;

use std::path::Path;

use support::removals::{Sandbox, plant, removal, text};

/// The sandbox's content repository with `roots` as `[start] removal_roots` and floor programs
/// `floor`, the class `taking` removing `ids`, and the removal rows `rows`, each root and each path
/// asserted to lie under the sandbox.
fn given(sandbox: &Sandbox, roots: &[&Path], floor: &[&str], ids: &[&str], rows: &[String]) {
    let floor: Vec<String> = floor.iter().map(|f| format!("{f:?}")).collect();
    let start = format!("floor_programs = [{}]\n", floor.join(", "));
    sandbox.given(roots, &start, ids, rows);
}

// Fails where the walk does not take a planted file and a planted directory a removal names, where
// it takes a path beside them no removal names, or where a second start records anything but
// `absent`.
#[test]
fn removal_takes_what_it_names_leaves_the_rest_and_finds_it_absent_the_second_time() {
    let sandbox = Sandbox::new();
    let roots = sandbox.base.join("roots");
    let file = roots.join("a.txt");
    let dir = roots.join("dir");
    let beside = roots.join("beside.txt");
    plant(&file, "a");
    plant(&dir.join("x"), "x");
    plant(&dir.join("y/z"), "z");
    plant(&beside, "b");
    let row = removal("tidy", &[file.to_str().unwrap(), dir.to_str().unwrap()]);
    given(&sandbox, &[&roots], &[], &["tidy"], &[row]);
    let out = sandbox.bind_and_wait();
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(!file.exists() && !dir.exists(), "the named paths are gone");
    assert!(beside.exists(), "the path no removal names stays");
    let outcomes: Vec<String> = sandbox.paths("tidy").into_iter().map(|p| p.1).collect();
    assert_eq!(outcomes, ["removed", "removed"]);
    assert_eq!(sandbox.outcome("tidy"), "passed");
    let again = sandbox.bind_and_wait();
    assert_eq!(again.status.code(), Some(0), "{}", text(&again));
    let outcomes: Vec<String> = sandbox.paths("tidy").into_iter().map(|p| p.1).collect();
    assert_eq!(outcomes, ["absent", "absent"]);
}

// Fails where an entry under a protected directory is opened for removal before the directory is
// refused: with the order turned, the walk takes the clone's file and only then finds its `.git`.
#[test]
fn removal_refuses_a_working_tree_before_anything_under_it_is_taken() {
    let sandbox = Sandbox::new();
    let roots = sandbox.base.join("roots");
    let clone = roots.join("clone");
    plant(&clone.join("file.txt"), "f");
    plant(&clone.join(".git/HEAD"), "ref: refs/heads/dev\n");
    let row = removal("clone", &[clone.to_str().unwrap()]);
    given(&sandbox, &[&roots], &[], &["clone"], &[row]);
    sandbox.bind_and_wait();
    assert!(
        clone.join("file.txt").exists(),
        "nothing under the clone was taken"
    );
    assert_eq!(sandbox.paths("clone")[0].1, "refused");
    assert_eq!(sandbox.paths("clone")[0].2, "a git working tree");
    assert_eq!(sandbox.outcome("clone"), "failed");
}

// Fails where a `.git` file, a bare repository or a directory holding a `.git` entry inside a
// directory taken away whole is taken, or where the directories above them are.
#[test]
fn removal_of_a_directory_whole_leaves_each_git_kind_with_every_directory_above_it() {
    let sandbox = Sandbox::new();
    let roots = sandbox.base.join("roots");
    let boxed = roots.join("box");
    plant(&boxed.join("loose.txt"), "l");
    plant(&boxed.join("sub/.git"), "gitdir: elsewhere\n");
    plant(&boxed.join("bare/HEAD"), "ref: refs/heads/dev\n");
    std::fs::create_dir_all(boxed.join("bare/objects")).unwrap();
    std::fs::create_dir_all(boxed.join("bare/refs")).unwrap();
    let row = removal("boxed", &[boxed.to_str().unwrap()]);
    given(&sandbox, &[&roots], &[], &["boxed"], &[row]);
    sandbox.bind_and_wait();
    assert!(
        !boxed.join("loose.txt").exists(),
        "what nothing protects is taken"
    );
    assert!(
        boxed.join("sub/.git").exists(),
        "the separated git directory's file stays"
    );
    assert!(
        boxed.join("bare/HEAD").exists(),
        "the bare repository stays"
    );
    assert_eq!(sandbox.paths("boxed")[0].1, "refused");
    assert_eq!(sandbox.outcome("boxed"), "failed");
}

// Fails where the walk asks no protection of what it reaches: a file git tracks in a clone under a
// root, and the clone's `.git` directory named by a removal directly, are then taken.
#[test]
fn removal_leaves_a_tracked_file_and_a_git_directory_named_directly() {
    let sandbox = Sandbox::new();
    let roots = sandbox.base.join("roots");
    let clone = roots.join("clone");
    let tracked = clone.join("tracked.txt");
    plant(&tracked, "t");
    support::seats::run_git(&clone, &["init", "-q"]);
    support::seats::run_git(&clone, &["add", "tracked.txt"]);
    support::seats::run_git(&clone, &["commit", "-qm", "tracked"]);
    let dot_git = clone.join(".git");
    let file = removal("tracked", &[tracked.to_str().unwrap()]);
    let git_dir = removal("dotgit", &[dot_git.to_str().unwrap()]);
    given(&sandbox, &[&roots], &[], &["dotgit", "tracked"], &[
        git_dir, file,
    ]);
    let out = sandbox.bind_and_wait();
    assert!(tracked.exists(), "the tracked file stays: {}", text(&out));
    assert!(dot_git.join("HEAD").exists(), "the git directory stays");
    for id in ["tracked", "dotgit"] {
        assert_eq!(sandbox.paths(id)[0].1, "refused", "{id}");
        assert_eq!(sandbox.outcome(id), "failed", "{id}");
    }
}

// Fails where a link a removal names is followed rather than unlinked, or where a link at a middle
// level of a path is followed: the file the links reach lies outside the root, inside the sandbox,
// and is there afterwards.
#[test]
fn removal_unlinks_a_link_it_names_and_follows_none_out_of_its_root() {
    let sandbox = Sandbox::new();
    let roots = sandbox.base.join("roots");
    let outside = sandbox.base.join("outside");
    let kept = outside.join("keep.txt");
    plant(&kept, "k");
    std::fs::create_dir_all(&roots).unwrap();
    let link = roots.join("link");
    let middle = roots.join("middle");
    std::os::unix::fs::symlink(&kept, &link).unwrap();
    std::os::unix::fs::symlink(&outside, &middle).unwrap();
    let through = middle.join("keep.txt");
    let row = removal("links", &[
        link.to_str().unwrap(),
        through.to_str().unwrap(),
    ]);
    given(&sandbox, &[&roots], &[], &["links"], &[row]);
    sandbox.bind_and_wait();
    assert!(
        std::fs::symlink_metadata(&link).is_err(),
        "the link is unlinked"
    );
    assert!(kept.exists(), "the file outside the root stays");
    let paths = sandbox.paths("links");
    assert_eq!(paths[0].1, "removed");
    assert_eq!(
        (paths[1].1.as_str(), paths[1].2.as_str()),
        ("failed", "a level is a link")
    );
}

// Fails where a floor program, `git` or one `[start] floor_programs` names, resolved through the
// search path and its links, or the engine's own executable, is taken, or where another program
// of the search path's directory is left.
#[test]
fn removal_leaves_the_floor_programs_and_the_engine_and_takes_another_program() {
    let sandbox = Sandbox::new();
    let root = sandbox.base.clone();
    let other = sandbox.path.join("other");
    plant(&other, "#!/bin/sh\n");
    let mut mode = std::fs::metadata(&other).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o755);
    std::fs::set_permissions(&other, mode).unwrap();
    let git = sandbox.path.join("git");
    let sh = sandbox.path.join("sh");
    let engine = sandbox.engine.clone();
    let row = removal("floor", &[
        other.to_str().unwrap(),
        git.to_str().unwrap(),
        sh.to_str().unwrap(),
        engine.to_str().unwrap(),
    ]);
    let whole = removal("path_whole", &[sandbox.path.to_str().unwrap()]);
    given(&sandbox, &[&root], &["sh"], &["floor", "path_whole"], &[
        row, whole,
    ]);
    sandbox.bind_and_wait();
    assert!(
        !other.exists(),
        "another program of the search path is taken"
    );
    for left in [&git, &sh, &engine] {
        assert!(
            std::fs::symlink_metadata(left).is_ok(),
            "{} stays",
            left.display()
        );
    }
    let why: Vec<String> = sandbox.paths("floor").into_iter().map(|p| p.2).collect();
    assert_eq!(why, [
        "",
        "a floor program",
        "a floor program",
        "the engine's own executable"
    ]);
    assert_eq!(sandbox.paths("path_whole")[0].1, "refused");
}

// Fails where the child's verb is listed by the help of homma or of `homma start`.
#[test]
fn removal_s_child_verb_is_in_no_help() {
    let sandbox = Sandbox::new();
    for args in [&["--help"][..], &["start", "--help"]] {
        let out = sandbox.run(&sandbox.home, args, &[]);
        let text = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(0), "{args:?}: {text}");
        assert!(
            text.contains("wait") || text.contains("start"),
            "{args:?} printed a help: {text}"
        );
        assert!(
            !text.contains("removal"),
            "{args:?} names the child's verb: {text}"
        );
    }
}

// Fails where the listing names an entry a removal row names, here the clone a removal is refused
// and leaves, where it leaves out an entry no row names, a file or a directory, where it reads a
// root it was not given, or where `show` does not list what was found by name.
#[test]
fn removal_s_listing_names_what_is_found_in_each_root_that_no_row_names() {
    let sandbox = Sandbox::new();
    let roots = sandbox.base.join("roots");
    let empty = sandbox.base.join("empty");
    let beside_roots = sandbox.base.join("beside-roots.txt");
    std::fs::create_dir_all(&empty).unwrap();
    plant(&roots.join("a.txt"), "a");
    plant(&roots.join("clone/.git/HEAD"), "ref: refs/heads/dev\n");
    plant(&roots.join("beside.txt"), "b");
    plant(&roots.join("sub/x"), "x");
    plant(&beside_roots, "o");
    let tidy = removal("tidy", &[roots.join("a.txt").to_str().unwrap()]);
    let clone = removal("clone", &[roots.join("clone").to_str().unwrap()]);
    sandbox.given(
        &[&roots, &empty],
        "found_seconds = 30\n",
        &["clone", "tidy"],
        &[clone, tidy],
    );
    sandbox.bind_and_wait();
    assert!(
        !roots.join("a.txt").exists(),
        "the removal ran before the listing"
    );
    let root = |p: &std::path::Path| p.display().to_string();
    assert_eq!(sandbox.found(), [
        (root(&roots), vec![
            "beside.txt".to_string(),
            "sub".to_string()
        ]),
        (root(&empty), vec![]),
    ]);
    assert_eq!(
        sandbox.record()["found"]["outcome"].as_str(),
        Some("passed")
    );
    let shown = text(&sandbox.start(&["show"], ""));
    let line = format!(
        "# found under the root `{}` and named by no removal and no keep: beside.txt, sub",
        root(&roots)
    );
    assert!(shown.contains(&line), "{shown}");
}

// Fails where a start that binds with roots and no `[start] found_seconds` lists anything, or where
// its record does not say that nothing is listed.
#[test]
fn removal_s_listing_with_found_seconds_unset_lists_nothing_and_the_record_says_so() {
    let sandbox = Sandbox::new();
    let roots = sandbox.base.join("roots");
    plant(&roots.join("beside.txt"), "b");
    let tidy = removal("tidy", &[roots.join("a.txt").to_str().unwrap()]);
    sandbox.given(&[&roots], "", &["tidy"], &[tidy]);
    let out = sandbox.bind_and_wait();
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    let rec = sandbox.record();
    assert!(rec.get("found").is_none(), "{rec:?}");
    assert_eq!(
        rec.get("unlisted").and_then(|u| u.as_str()),
        Some("nothing under the roots is listed: `[start] found_seconds` is unset")
    );
}

// Fails where the listing's child verb is listed by the help of homma or of `homma start`.
#[test]
fn removal_s_listing_verb_is_in_no_help() {
    let sandbox = Sandbox::new();
    for args in [&["--help"][..], &["start", "--help"]] {
        let out = sandbox.run(&sandbox.home, args, &[]);
        let text = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(0), "{args:?}: {text}");
        assert!(
            text.contains("wait") || text.contains("start"),
            "{args:?}: {text}"
        );
        assert!(
            !text
                .lines()
                .any(|l| l.split_whitespace().next() == Some("found")),
            "{args:?} names the listing's verb: {text}"
        );
    }
}
