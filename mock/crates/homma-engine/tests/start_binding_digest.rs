//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start that binds names the binding by the bytes its bind wrote, and part 3 refuses where the
//! binding record has other bytes by then: the clone bound again from another tree between the bind
//! and part 3. The bind from the other tree is made by a `git` on the path that appends to the
//! record the first time git is run after the start record names the binding.

mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use support::seats::{put, record_path};
use support::start::{at, listing, run_in, said, with_agent_classes};
use support::steps::{held, step, with_own};

/// A directory holding a `git` that binds the clone again, from "another tree", once the start
/// record names the binding, then runs the real one.
fn rebinding_git(root: &Path) -> tempfile::TempDir {
    let real = std::process::Command::new("sh")
        .args(["-c", "command -v git"])
        .output()
        .unwrap();
    let real = String::from_utf8(real.stdout).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let start = support::start::record_path(root);
    let script = format!(
        "#!/bin/sh\nif [ ! -e '{mark}' ] && [ -f '{start}' ] && grep -q '^binding = ' '{start}'; then\n  : > \
         '{mark}'\n  printf '# bound again from another tree\\n' >> '{binding}'\nfi\nexec {real} \
         \"$@\"\n",
        mark = dir.path().join("rebound").display(),
        start = start.display(),
        binding = record_path(root).display(),
        real = real.trim(),
    );
    put(dir.path(), "git", &script);
    let mut mode = std::fs::metadata(dir.path().join("git"))
        .unwrap()
        .permissions();
    mode.set_mode(0o755);
    std::fs::set_permissions(dir.path().join("git"), mode).unwrap();
    dir
}

// Mutation: a part 3 that does not compare the digest of the binding record with the one the start
// record names lays the other tree's seat in this tree, which fails the exit, the record and the
// listing of the files written.
#[test]
fn a_clone_bound_again_between_the_bind_and_part_3_is_refused_with_nothing_written() {
    let d = with_own(&[step("a", &["true"], "")]);
    with_agent_classes(d.path());
    let wrapper = rebinding_git(d.path());
    let before = listing(&d.path().join(".claude"));
    let path = format!(
        "{}:{}",
        wrapper.path().display(),
        std::env::var("PATH").unwrap()
    );
    let out = run_in(
        d.path(),
        d.path(),
        None,
        &[],
        "{\"source\":\"startup\"}",
        &[("PATH", &path)],
    );
    assert!(
        wrapper.path().join("rebound").exists(),
        "the clone was bound again: {}",
        said(&out)
    );
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(
        support::seats::text(&out).contains("bound again elsewhere"),
        "{}",
        said(&out)
    );
    let record = support::start::record(d.path()).unwrap();
    assert_eq!(
        record.get("refused").and_then(|v| v.as_str()),
        Some("surface")
    );
    assert_eq!(
        listing(&d.path().join(".claude")),
        before,
        "no agent file and no local settings were written"
    );
    assert!(
        !d.path().join(".git/homma/generated.toml").exists(),
        "no generation record was written"
    );
    assert_eq!(held(d.path()).status.code(), Some(2), "the calls are held");
}
