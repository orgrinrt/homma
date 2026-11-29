//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The check over the ways a repository reaches it: a partial clone, whose
//! tags' blobs git fetches as they are read, answers as a full clone does, and
//! a package its manifests name outside cargo is read without the registry
//! answering for it.

use super::members_tests::{Repo, on_crates_io, package, said, unpublished};
use super::*;
use crate::release::sh;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = sh::run(dir, "git", args).unwrap();
    assert!(out.ok(), "git {}: {}", args.join(" "), out.log());
    out.stdout
}

/// Released at `v0.1.0` with no member and at `v0.1.1` with `m-macros`, then
/// `m-core` added on `dev`; the remote serves filtered clones, and its `HEAD`
/// is `dev`, so a clone checks out `dev` alone.
fn released_with_a_late_member() -> Repo {
    let r = Repo::new("m");
    r.write(
        "Cargo.toml",
        &format!("{}\n[workspace]\nmembers = []\n", package("m", "0.1.0")),
    );
    r.commit_all("feat: first");
    r.release("v0.1.0");
    r.write(
        "Cargo.toml",
        &format!(
            "{}\n[workspace]\nmembers = [\"m-macros\"]\n",
            package("m", "0.1.1")
        ),
    );
    r.write("m-macros/Cargo.toml", &package("m-macros", "0.1.1"));
    r.commit_all("feat: add the macros");
    r.release("v0.1.1");
    r.dev();
    r.write(
        "Cargo.toml",
        &format!(
            "{}\n[workspace]\nmembers = [\"m-macros\", \"m-core\"]\n",
            package("m", "0.1.1")
        ),
    );
    r.write("m-core/Cargo.toml", &package("m-core", "0.1.1"));
    r.commit_all("feat: add the core");
    r.push_dev();
    git(r.bare(), &["config", "uploadpack.allowFilter", "true"]);
    git(r.bare(), &["symbolic-ref", "HEAD", "refs/heads/dev"]);
    r
}

/// A clone of `r`'s remote at `<into>/m`, made with `args`, on `dev`, with
/// `main` made from the remote's without checking it out.
fn clone(r: &Repo, into: &Path, args: &[&str]) -> std::path::PathBuf {
    let url = format!("file://{}", r.bare().display());
    let mut all = vec!["clone", "--quiet"];
    all.extend_from_slice(args);
    all.extend_from_slice(&[url.as_str(), "m"]);
    git(into, &all);
    let root = into.join("m");
    git(&root, &["branch", "--quiet", "main", "origin/main"]);
    root
}

/// The names of the crates the tree at `tag` holds, as the check lists them.
fn names_at(root: &Path, tag: &str) -> Vec<String> {
    let at = super::super::tree::TreeAt::read(root, tag).unwrap();
    super::super::packages::crates_in(&at)
        .unwrap()
        .into_iter()
        .map(|c| c.name)
        .collect()
}

/// Every finding, as its id, severity and message.
fn said_all(findings: &[Finding]) -> Vec<(String, CheckSeverity, String)> {
    findings
        .iter()
        .map(|f| (f.id.clone(), f.severity, f.message.clone()))
        .collect()
}

// Mutation: a tag's manifests read from local objects only, with a blob the
// clone does not hold read as absent, finds no root manifest at a tag in the
// partial clone, so the crates it lists there part from the full clone's.
// The check's findings agree as well: its other reads of a tag's manifest
// fetch the blob first, which is why the listing is asked before them.
#[test]
fn a_partial_clone_answers_as_a_full_clone_does() {
    let r = released_with_a_late_member();
    let full_dir = tempfile::tempdir().unwrap();
    let full = clone(&r, full_dir.path(), &[]);
    let part_dir = tempfile::tempdir().unwrap();
    let part = clone(&r, part_dir.path(), &["--filter=blob:none"]);
    // the partial clone lacks blobs of the tags' trees, or the case is empty
    let objects = git(&part, &[
        "rev-list",
        "--objects",
        "--missing=print",
        "--all",
    ]);
    assert!(
        objects.lines().any(|l| l.starts_with('?')),
        "the partial clone holds every blob: {objects}"
    );
    // each tag's crates first, before anything else in the check has read a
    // blob of the partial clone and so fetched it
    for tag in ["v0.1.0", "v0.1.1"] {
        assert_eq!(names_at(&part, tag), names_at(&full, tag), "at {tag}");
    }
    let p = on_crates_io(&[("m", &["0.1.0", "0.1.1"])]);
    let of_full = r.check_at(&full, &p);
    assert_eq!(
        unpublished(&of_full),
        [said(CheckSeverity::Error, "v0.1.1", "m-macros")],
        "{of_full:?}"
    );
    let of_part = r.check_at(&part, &p);
    assert_eq!(said_all(&of_part), said_all(&of_full));
}

// Mutation: a listed manifest git cannot fetch read as absent lists no crate
// at `v0.1.0`, the tag whose blobs the partial clone never fetched, and the
// read reports a tree without the root's package; the full clone listing it
// is the control.
#[test]
fn a_blob_a_partial_clone_cannot_fetch_is_an_error() {
    let r = released_with_a_late_member();
    let full_dir = tempfile::tempdir().unwrap();
    let full = clone(&r, full_dir.path(), &[]);
    let part_dir = tempfile::tempdir().unwrap();
    let part = clone(&r, part_dir.path(), &["--filter=blob:none"]);
    git(&part, &[
        "remote",
        "set-url",
        "origin",
        "/nonexistent/promisor",
    ]);
    let names = |root: &Path| {
        super::super::tree::TreeAt::read(root, "v0.1.0").and_then(|at| {
            super::super::packages::crates_in(&at)
                .map(|cs| cs.into_iter().map(|c| c.name).collect::<Vec<_>>())
        })
    };
    assert_eq!(names(&full).unwrap(), ["m"]);
    let err = names(&part).err();
    assert!(matches!(err, Some(git::GitError::Missing(_))), "{err:?}");
}

// Mutation: walking only the packages the registry answered for, or adding
// the shipped crates alone to them, never reads the jsr or npm name, and the
// release left half done at `v0.1.0` goes unreported on both registries.
#[test]
fn a_jsr_and_npm_package_the_registry_never_answered_for_is_read() {
    let r = Repo::new("d");
    r.write(
        "deno.json",
        "{ \"name\": \"@s/d\", \"version\": \"0.1.0\" }\n",
    );
    r.write(
        "package.json",
        "{ \"name\": \"d\", \"version\": \"0.1.0\" }\n",
    );
    r.commit_all("feat: first");
    r.release("v0.1.0");
    r.dev();
    r.push_dev();
    let findings = r.check(&Published::default());
    let mut got = unpublished(&findings);
    got.sort_by(|a, b| a.1.cmp(&b.1));
    let mut want = vec![
        (
            CheckSeverity::Error,
            format!("`v0.1.0` is not on {} as @s/d", Registry::Jsr),
        ),
        (
            CheckSeverity::Error,
            format!("`v0.1.0` is not on {} as d", Registry::Npm),
        ),
    ];
    want.sort_by(|a, b| a.1.cmp(&b.1));
    assert_eq!(got, want, "{findings:?}");
}
