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

/// `git` in `dir` with lazy fetching left on whatever the environment says,
/// so an exported `GIT_NO_LAZY_FETCH` does not read as the code regressing.
/// The check's own git calls inherit the environment: a run with that
/// variable exported fails these tests at the check, as it fails the check.
fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .current_dir(dir)
        .args(args)
        .env_remove("GIT_NO_LAZY_FETCH")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {}: {}",
        args.join(" "),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Whether the blob at `spec` is missing from the clone at `root`, read
/// without fetching it.
fn lacks(root: &Path, spec: &str) -> bool {
    let blob = git(root, &["rev-parse", spec]);
    let missing = git(root, &["rev-list", "--objects", "--missing=print", "--all"]);
    missing
        .lines()
        .any(|l| l.strip_prefix('?') == Some(blob.trim()))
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
    r.commit_all("chore: release 0.1.1");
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
    // so the blob `v0.1.1` holds for `m-macros` is not the one a clone of
    // `dev` checks out, and only the read of that tag's crates fetches it
    r.write(
        "m-macros/Cargo.toml",
        &format!("{}description = \"macros\"\n", package("m-macros", "0.1.1")),
    );
    r.commit_all("feat: add the core");
    r.push_dev();
    git(r.bare(), &["config", "uploadpack.allowFilter", "true"]);
    git(r.bare(), &["symbolic-ref", "HEAD", "refs/heads/dev"]);
    r
}

fn url(r: &Repo) -> String {
    format!("file://{}", r.bare().display())
}

/// A clone of `r`'s remote at `<into>/m`, made with `args` and the remote
/// named `remote`, on `dev`, with `main` made from the remote's without
/// checking it out.
fn clone_as(r: &Repo, into: &Path, remote: &str, args: &[&str]) -> std::path::PathBuf {
    let url = url(r);
    let mut all = vec!["clone", "--quiet", "--origin", remote];
    all.extend_from_slice(args);
    all.extend_from_slice(&[url.as_str(), "m"]);
    git(into, &all);
    let root = into.join("m");
    git(&root, &[
        "branch",
        "--quiet",
        "main",
        &format!("{remote}/main"),
    ]);
    root
}

fn clone(r: &Repo, into: &Path, args: &[&str]) -> std::path::PathBuf {
    clone_as(r, into, "origin", args)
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
// clone does not hold read as absent, finds no `m-macros` at `v0.1.1` in a
// partial clone nothing has read, so the check there drops the error the
// full clone reports; over the first partial clone, the crates listed at a
// tag part from the full clone's.
#[test]
fn a_partial_clone_answers_as_a_full_clone_does() {
    let r = released_with_a_late_member();
    let full_dir = tempfile::tempdir().unwrap();
    let full = clone(&r, full_dir.path(), &[]);
    let p = on_crates_io(&[("m", &["0.1.0", "0.1.1"])]);
    let of_full = r.check_at(&full, &p);
    assert_eq!(
        unpublished(&of_full),
        [said(CheckSeverity::Error, "v0.1.1", "m-macros")],
        "{of_full:?}"
    );
    // the check over a partial clone nothing has read: its tags' manifests
    // are not local until the check reads them, or the case is empty
    let unread_dir = tempfile::tempdir().unwrap();
    let unread = clone(&r, unread_dir.path(), &["--filter=blob:none"]);
    for spec in ["v0.1.0:Cargo.toml", "v0.1.1:m-macros/Cargo.toml"] {
        assert!(lacks(&unread, spec), "the partial clone holds {spec}");
    }
    let of_unread = r.check_at(&unread, &p);
    assert_eq!(said_all(&of_unread), said_all(&of_full));
    // each tag's crates as the listing reads them, over a second partial clone
    let part_dir = tempfile::tempdir().unwrap();
    let part = clone(&r, part_dir.path(), &["--filter=blob:none"]);
    assert!(lacks(&part, "v0.1.0:Cargo.toml"));
    for tag in ["v0.1.0", "v0.1.1"] {
        assert_eq!(names_at(&part, tag), names_at(&full, tag), "at {tag}");
    }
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

// Mutation: the check taking a tag whose crates could not be listed as one
// holding none, `unwrap_or_default` where it passes the error on, runs to
// its findings over a clone whose promisor is gone and says nothing of the
// tag it could not read.
#[test]
fn the_check_over_a_tag_it_cannot_fetch_is_an_error() {
    let r = released_with_a_late_member();
    // the promisor is `up`; `origin`, the remote the check reads, is the
    // same repository, so only the lazy fetch is broken
    let part_dir = tempfile::tempdir().unwrap();
    let part = clone_as(&r, part_dir.path(), "up", &["--filter=blob:none"]);
    git(&part, &["remote", "add", "origin", &url(&r)]);
    git(&part, &["fetch", "--quiet", "origin"]);
    git(&part, &[
        "branch",
        "--quiet",
        "--set-upstream-to",
        "origin/dev",
        "dev",
    ]);
    git(&part, &["remote", "set-url", "up", "/nonexistent/promisor"]);
    assert!(lacks(&part, "v0.1.0:Cargo.toml"));
    let p = on_crates_io(&[("m", &["0.1.0", "0.1.1"])]);
    let got = r.try_check_at(&part, &p);
    assert!(
        matches!(&got, Err(git::GitError::Missing(what)) if what.contains("v0.1.0:Cargo.toml")),
        "{got:?}"
    );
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
    r.write("CHANGELOG.md", "0.1.0\n");
    r.commit_all("chore: release 0.1.0");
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
