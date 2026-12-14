//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The roots of a start's removals as the run reads them: a root that is a git working tree or a
//! git directory, or lies in one, refuses every path under it before anything under it is opened.
//! Each run is a copy of the built engine in a sandbox of its own, every root and every path a
//! removal names lying under the sandbox, asserted before the start runs.

#![cfg(target_os = "linux")]

mod support;

use support::removals::{Sandbox, plant, removal, text};

// Fails where the root's own entries are not asked before the walk goes under it: the file under a
// root holding `.git` is then taken.
#[test]
fn removal_root_holding_a_git_entry_refuses_every_path_under_it() {
    let sandbox = Sandbox::new();
    let root = sandbox.base.join("clone");
    let file = root.join("a.txt");
    plant(&file, "a");
    plant(&root.join(".git/HEAD"), "ref: refs/heads/dev\n");
    let row = removal("tidy", &[file.to_str().unwrap()]);
    sandbox.given(&[&root], "", &["tidy"], &[row]);
    let out = sandbox.bind_and_wait();
    assert!(
        file.exists(),
        "the file under the clone stays: {}",
        text(&out)
    );
    assert_eq!(sandbox.paths("tidy"), [(
        file.display().to_string(),
        "refused".to_string(),
        "its root is a git working tree".to_string()
    )]);
    assert_eq!(sandbox.outcome("tidy"), "failed");
}

// Fails where a root holding `HEAD`, `objects` and `refs` is not asked of the protection before
// the walk goes under it: the file in its `objects` is then taken.
#[test]
fn removal_root_that_is_a_git_directory_refuses_every_path_under_it() {
    let sandbox = Sandbox::new();
    let root = sandbox.base.join("bare");
    let file = root.join("objects/loose");
    plant(&root.join("HEAD"), "ref: refs/heads/dev\n");
    plant(&file, "o");
    std::fs::create_dir_all(root.join("refs")).unwrap();
    let row = removal("tidy", &[file.to_str().unwrap()]);
    sandbox.given(&[&root], "", &["tidy"], &[row]);
    let out = sandbox.bind_and_wait();
    assert!(file.exists(), "the object stays: {}", text(&out));
    assert_eq!(sandbox.paths("tidy")[0].1, "refused");
    assert_eq!(sandbox.paths("tidy")[0].2, "its root is a git directory");
    assert_eq!(sandbox.outcome("tidy"), "failed");
}

// Fails where the directories above a root are not asked: the file under a root lying inside a
// working tree is then taken.
#[test]
fn removal_root_inside_a_git_working_tree_refuses_every_path_under_it() {
    let sandbox = Sandbox::new();
    let tree = sandbox.base.join("tree");
    let root = tree.join("sub");
    let file = root.join("a.txt");
    plant(&tree.join(".git/HEAD"), "ref: refs/heads/dev\n");
    plant(&file, "a");
    let row = removal("tidy", &[file.to_str().unwrap()]);
    sandbox.given(&[&root], "", &["tidy"], &[row]);
    let out = sandbox.bind_and_wait();
    assert!(
        file.exists(),
        "the file inside the tree stays: {}",
        text(&out)
    );
    assert_eq!(sandbox.paths("tidy")[0].1, "refused");
    assert_eq!(
        sandbox.paths("tidy")[0].2,
        "its root lies in a git working tree"
    );
    assert_eq!(sandbox.outcome("tidy"), "failed");
}

// Fails where a root that is a link is followed to a target under no root: the files there, inside
// the sandbox, are then taken by the removals under the link.
#[test]
fn removal_root_that_is_a_link_to_a_target_under_no_root_fails_each_removal_under_it() {
    let sandbox = Sandbox::new();
    let elsewhere = sandbox.base.join("elsewhere");
    let root = sandbox.base.join("linked");
    plant(&elsewhere.join("a.txt"), "a");
    plant(&elsewhere.join("b.txt"), "b");
    std::os::unix::fs::symlink(&elsewhere, &root).unwrap();
    let one = removal("one", &[root.join("a.txt").to_str().unwrap()]);
    let two = removal("two", &[root.join("b.txt").to_str().unwrap()]);
    sandbox.given(&[&root], "", &["one", "two"], &[one, two]);
    let out = sandbox.bind_and_wait();
    for (id, name) in [("one", "a.txt"), ("two", "b.txt")] {
        assert!(
            elsewhere.join(name).exists(),
            "the target's {name} stays: {}",
            text(&out)
        );
        assert_eq!(sandbox.paths(id)[0].1, "failed");
        assert_eq!(
            sandbox.paths(id)[0].2,
            "its root is a link to a target under no root"
        );
        assert_eq!(sandbox.outcome(id), "failed");
    }
}
