//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! Where a whole run pushes, and the remotes it refuses before anything moves.

use super::bump::{Updating, patch as patch_by};
use super::*;

/// A patch release of `f` at the tip of its trunk.
fn patch(f: &Fixture, dry_run: bool) -> Result<Result<Released, Plan>, ReleaseError> {
    let runner = Fake(RefCell::new(Vec::new()));
    let forge = Recorder::default();
    let p = published();
    release(
        &setup(&runner, &client(&forge), &p, "dev"),
        f.root(),
        Level::Patch,
        Some(&green_run(&f.git(&["rev-parse", "dev"]))),
        dry_run,
    )
}

fn at_origin(f: &Fixture) -> Vec<String> {
    let refs = git::named(
        f.origin(),
        &["for-each-ref", "--format=%(refname)"],
        &[],
        None,
    );
    refs.unwrap().stdout.lines().map(str::to_string).collect()
}

#[test]
fn a_release_reaches_the_refs_it_names_whatever_the_clone_sends_a_bare_name_to() {
    // Mutation: a push with no destination, which the settings give one of their own; the run then
    // tags a release its release line does not hold.
    let review = [
        ("remote.origin.push", "refs/heads/*:refs/for/*"),
        ("remote.origin.push", "refs/tags/*:refs/held/*"),
    ];
    let upstream = [
        ("push.default", "upstream"),
        ("branch.dev.remote", "origin"),
        ("branch.dev.merge", "refs/heads/elsewhere"),
        ("branch.main.remote", "origin"),
        ("branch.main.merge", "refs/heads/elsewhere"),
    ];
    for settings in [&review[..], &upstream[..]] {
        let f = Fixture::new();
        for (key, value) in settings {
            f.git(&["config", "--add", key, value]);
        }
        let done = patch(&f, false).unwrap().unwrap();
        assert_eq!(at_origin(&f), [
            "refs/heads/badges",
            "refs/heads/dev",
            "refs/heads/main",
            "refs/tags/v0.1.0",
            "refs/tags/v0.1.1"
        ]);
        for (at, sha) in [
            ("refs/heads/dev", &done.bump_sha),
            ("refs/heads/main", &done.tag_sha),
            ("refs/tags/v0.1.1", &done.tag_sha),
            ("refs/heads/badges", &done.badges_sha),
        ] {
            assert_eq!(git::sha(f.origin(), at).unwrap(), *sha, "{at}");
        }
    }
}

#[test]
fn a_remote_that_takes_no_single_ref_refuses_a_run_before_anything_moves() {
    // Mutation: the remote asked at the first push leaves the bump on the trunk; or at a run alone,
    // and the one that finishes a release publishes and stops at the badges.
    let other = tempfile::tempdir().unwrap();
    for mirror in [false, true] {
        let f = Fixture::new();
        if mirror {
            f.git(&["config", "remote.origin.mirror", "true"]);
        } else {
            for at in [f.origin(), other.path()] {
                let at = at.to_str().unwrap();
                f.git(&["config", "--add", "remote.origin.pushurl", at]);
            }
        }
        let why = if mirror { "set as a mirror" } else { "has 2 push addresses" };
        let before = [f.git(&["for-each-ref"]), f.git(&["status", "--porcelain"])];
        let held = at_origin(&f);
        for dry_run in [true, false] {
            let said = patch(&f, dry_run).unwrap_err().to_string();
            assert!(said.contains(why), "{said}");
        }
        let runner = Fake(RefCell::new(Vec::new()));
        let forge = Recorder::default();
        let p = published();
        let finished = crate::release::resume::finish(
            &setup(&runner, &client(&forge), &p, "dev"),
            f.root(),
            &Version::new(0, 1, 0),
            None,
            false,
        );
        let said = finished.expect_err("it is refused").to_string();
        assert!(said.contains(why), "{said}");
        assert!(runner.0.borrow().is_empty() && forge.events.borrow().is_empty());
        let after = [f.git(&["for-each-ref"]), f.git(&["status", "--porcelain"])];
        assert_eq!(after, before);
        assert_eq!(at_origin(&f), held);
    }
}

#[test]
fn a_submodule_the_push_refuses_stops_a_run_at_the_trunk_with_nothing_gone() {
    // Mutation: the check left out of the run's own pushes, and a release names a commit of a
    // submodule nobody else can have; or the submodule pushed with it.
    let f = Fixture::new();
    let theirs = tempfile::tempdir().unwrap();
    let sub = f.root().join("sub");
    std::fs::create_dir(&sub).unwrap();
    git::named(theirs.path(), &["init", "--quiet", "--bare"], &[], None).unwrap();
    let of_sub = |args: &[&str]| {
        let out = git::named(&sub, args, &[], None).unwrap();
        assert!(out.ok(), "{}", out.log());
    };
    for args in [
        &["init", "--quiet", "-b", "main"][..],
        &["config", "user.email", "t@t"],
        &["config", "user.name", "t"],
        &["config", "commit.gpgsign", "false"],
        &["remote", "add", "origin", theirs.path().to_str().unwrap()],
        &["commit", "--quiet", "--allow-empty", "-m", "feat: first"],
        &["push", "--quiet", "origin", "main"],
    ] {
        of_sub(args);
    }
    let modules = "[submodule \"sub\"]\n\tpath = sub\n\turl = ../sub\n";
    std::fs::write(f.root().join(".gitmodules"), modules).unwrap();
    let moves = "pre-release-hook = [\"git\", \"-C\", \"sub\", \"commit\", \"-q\", \"--allow-empty\", \"-m\", \"feat: unsaid\"]\n";
    std::fs::write(f.root().join("release.toml"), moves).unwrap();
    f.git(&["add", "."]);
    f.git(&["commit", "--quiet", "-m", "feat: name it"]);
    f.git(&["push", "--quiet", "origin", "dev"]);
    f.git(&["config", "push.recurseSubmodules", "on-demand"]);
    let (held, was) = (at_origin(&f), git::sha(theirs.path(), "main").unwrap());
    let tip = git::sha(f.origin(), "dev").unwrap();
    let said = patch_by(&f, &Updating::new(), false)
        .unwrap_err()
        .to_string();
    assert!(said.contains("sub"), "{said}");
    assert_eq!(
        (at_origin(&f), git::sha(f.origin(), "dev").unwrap()),
        (held, tip)
    );
    assert_eq!(git::sha(theirs.path(), "main").unwrap(), was);
}
