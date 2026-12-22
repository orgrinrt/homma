//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the configured hooks path names where a part of it is a home, is not there, or is nothing
//! but slashes.

use super::*;
use crate::testing::{init_repo, set_hooks_path};

/// A repository, and the directory git-shook generates in it, which is not made.
fn repo() -> (tempfile::TempDir, PathBuf) {
    let d = tempfile::tempdir().unwrap();
    init_repo(d.path());
    let shook = crate::hooks::shook::hooks_dir(d.path()).unwrap();
    assert!(!shook.exists());
    (d, shook)
}

/// What the value `value` names in the repository at `root`.
fn named(root: &Path, value: &str) -> Option<PathBuf> {
    set_hooks_path(root, value);
    hooks_path(root).unwrap()
}

// Mutation that fails it: the value read as text, which takes `~` for a directory of the clone.
#[test]
fn a_leading_tilde_is_a_home_and_not_a_directory_of_the_clone() {
    let (d, _) = repo();
    let root = d.path().canonicalize().unwrap();
    let read = named(d.path(), "~/no-such-directory-here/hooks").unwrap();
    assert!(read.is_absolute(), "{read:?}");
    assert!(!read.starts_with(&root), "{read:?}");
    assert!(read.ends_with("no-such-directory-here/hooks"), "{read:?}");
    assert!(!read.to_string_lossy().contains('~'), "{read:?}");
    // One anywhere else is a character of the name, which is the control.
    assert_eq!(named(d.path(), "a~/hooks"), Some(root.join("a~/hooks")));
}

// Mutation that fails it: every failure of git read as no value set, which answers `None`.
#[test]
fn a_name_git_cannot_resolve_is_git_s_error_and_not_a_path_that_is_not_set() {
    let (d, _) = repo();
    assert_eq!(hooks_path(d.path()).unwrap(), None);
    set_hooks_path(d.path(), "~no-such-user-here/hooks");
    match hooks_path(d.path()) {
        Err(HookError::Git(e)) => assert!(e.to_string().contains("no-such-user-here"), "{e}"),
        other => panic!("{other:?}"),
    }
    assert!(reach(d.path(), "pre-push").is_err());
}

// Mutation that fails it: the steps of the path taken off by its spelling, which reads the value as
// git-shook's directory.
#[test]
fn a_step_back_after_a_directory_that_is_not_there_is_kept_as_written() {
    let (d, shook) = repo();
    let git = shook.parent().unwrap().parent().unwrap().to_path_buf();
    let written = git.join("missing/../shook/hooks");
    assert_eq!(
        named(d.path(), written.to_str().unwrap()).map(PathBuf::into_os_string),
        Some(written.clone().into_os_string())
    );
    assert_ne!(named(d.path(), written.to_str().unwrap()), Some(shook));
    // With the directory there the system answers, which is the control.
    std::fs::create_dir_all(git.join("missing")).unwrap();
    std::fs::create_dir_all(git.join("shook/hooks")).unwrap();
    assert_eq!(
        named(d.path(), written.to_str().unwrap()),
        Some(git.join("shook/hooks"))
    );
}

// Mutation that fails it: the link read for its target, which names git-shook's directory before
// there is one.
#[test]
fn a_link_that_points_nowhere_is_kept_as_written_after_the_directory_it_stands_in() {
    let (d, shook) = repo();
    let root = d.path().canonicalize().unwrap();
    std::os::unix::fs::symlink(&shook, d.path().join("link")).unwrap();
    assert_eq!(named(d.path(), "link"), Some(root.join("link")));
    assert_eq!(named(d.path(), "link/more"), Some(root.join("link/more")));
    std::fs::create_dir_all(&shook).unwrap();
    assert_eq!(named(d.path(), "link"), Some(shook));
}

#[test]
fn a_value_of_slashes_alone_is_the_root_of_the_system() {
    let (d, _) = repo();
    for value in ["/", "//", "///"] {
        assert_eq!(named(d.path(), value), Some(PathBuf::from("/")), "{value}");
    }
}
