//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What the check makes of the newest tag where no registry holds the package:
//! a release run began it, and it blocks, or nobody did, and it warns. Each
//! test plants the commits of a run, or of a hand, under a tag in a real
//! repository with a bare remote, and reads the check's finding.

use std::cell::Cell;
use std::path::Path;

use homma_api::{CheckSeverity, Finding, Markers};

use crate::release::check::{Inputs, blocked, check};
use crate::release::packages::Published;
use crate::release::registry::Registry;
use crate::release::sh;

struct Repo {
    work:  tempfile::TempDir,
    bare:  tempfile::TempDir,
    files: Cell<u32>,
}

impl Repo {
    /// A crate at `version` on `main`, one commit, pushed with `dev` beside
    /// it, the remote's `HEAD` on `dev`.
    fn new(version: &str) -> Self {
        let r = Repo {
            work:  tempfile::tempdir().unwrap(),
            bare:  tempfile::tempdir().unwrap(),
            files: Cell::new(0),
        };
        run(r.bare.path(), &["init", "--quiet", "--bare"]);
        run(r.bare.path(), &["symbolic-ref", "HEAD", "refs/heads/dev"]);
        r.git(&["init", "--quiet", "-b", "main"]);
        r.git(&["config", "user.email", "t@t"]);
        r.git(&["config", "user.name", "t"]);
        r.git(&["config", "tag.gpgsign", "false"]);
        r.git(&["config", "commit.gpgsign", "false"]);
        r.git(&["remote", "add", "origin", r.bare.path().to_str().unwrap()]);
        r.manifest(version);
        // what a reader lands on, so the warn rows over it stay quiet
        std::fs::write(r.root().join("README.md"), "x\n").unwrap();
        std::fs::write(r.root().join("LICENSE"), "x\n").unwrap();
        r.git(&["add", "Cargo.toml", "README.md", "LICENSE"]);
        r.git(&["commit", "--quiet", "-m", "feat: first"]);
        r.git(&["branch", "dev"]);
        r.git(&["push", "--quiet", "origin", "main", "dev"]);
        r
    }

    fn root(&self) -> &Path {
        self.work.path()
    }

    fn git(&self, args: &[&str]) {
        run(self.root(), args);
    }

    fn manifest(&self, version: &str) {
        std::fs::write(
            self.root().join("Cargo.toml"),
            format!("[package]\nname = \"x\"\nversion = \"{version}\"\n"),
        )
        .unwrap();
    }

    /// A commit of its own file named `subject`, on the checked-out branch.
    fn commit(&self, subject: &str) {
        let n = self.files.get();
        self.files.set(n + 1);
        std::fs::write(self.root().join(format!("f{n}")), "x").unwrap();
        self.git(&["add", &format!("f{n}")]);
        self.git(&["commit", "--quiet", "-m", subject]);
    }

    /// The tip pushed to both branches the check reads.
    fn push(&self) {
        self.git(&["branch", "--force", "dev", "main"]);
        self.git(&["push", "--quiet", "origin", "main", "dev"]);
    }

    fn tag(&self, name: &str) {
        self.git(&["tag", "-a", name, "-m", name]);
        self.git(&["push", "--quiet", "origin", &format!("refs/tags/{name}")]);
    }
}

fn run(dir: &Path, args: &[&str]) {
    let out = sh::run(dir, "git", args).unwrap();
    assert!(out.ok(), "git {}: {}", args.join(" "), out.log());
}

fn published(live: &[&str], yanked: &[&str]) -> Published {
    let key = (Registry::CratesIo, "x".to_string());
    let mut p = Published::default();
    let all = |vs: &[&str]| vs.iter().map(|v| v.parse().unwrap()).collect::<Vec<_>>();
    p.versions.insert(key.clone(), all(live));
    if !yanked.is_empty() {
        p.yanked.insert(key, all(yanked));
    }
    p
}

fn findings(root: &Path, published: &Published) -> Vec<Finding> {
    check(&Inputs {
        root,
        repo: "x",
        remote: "origin",
        trunk: "dev",
        release: "main",
        target: None,
        published,
        markers: &Markers::default(),
        texts: &homma_api::CommitTexts::default(),
    })
    .unwrap()
}

/// The check says `reg.unpublished` once and nothing else, at `severity`, and
/// blocks exactly where that is an error.
fn only_unpublished(got: &[Finding], severity: CheckSeverity) {
    let said: Vec<_> = got.iter().map(|f| (f.id.as_str(), f.severity)).collect();
    assert_eq!(said, [("reg.unpublished", severity)], "{got:?}");
    assert_eq!(blocked(got), severity == CheckSeverity::Error, "{got:?}");
}

// Mutation: the severity left as it was, blocking on the newest tag whatever
// began it, reads this tag as a release half done.
#[test]
fn a_newest_tag_no_run_began_of_a_package_no_registry_holds_warns() {
    let r = Repo::new("0.1.0");
    r.commit("docs: by hand");
    r.push();
    r.tag("v0.1.0");
    let got = findings(r.root(), &published(&[], &[]));
    only_unpublished(&got, CheckSeverity::Warn);
}

// Mutation: a warning wherever the registry holds nothing, a run's bump read
// for none.
#[test]
fn a_newest_tag_a_run_began_blocks_though_no_registry_holds_the_package() {
    let r = Repo::new("0.1.0");
    r.commit("chore: release 0.1.0");
    r.push();
    r.tag("v0.1.0");
    let got = findings(r.root(), &published(&[], &[]));
    only_unpublished(&got, CheckSeverity::Error);
}

// Mutation: the registry's live versions read alone, a package with only a
// yanked version held as nothing; the tag's own version read alone, the
// other version held read as nothing, which warns at the first.
#[test]
fn a_newest_tag_no_run_began_blocks_where_the_registry_holds_a_version() {
    let r = Repo::new("0.1.0");
    r.tag("v0.1.0");
    r.manifest("0.2.0");
    r.git(&["commit", "--quiet", "-am", "feat: second"]);
    r.push();
    r.tag("v0.2.0");
    let live = findings(r.root(), &published(&["0.1.0"], &[]));
    only_unpublished(&live, CheckSeverity::Error);
    let yanked = findings(r.root(), &published(&[], &["0.1.0"]));
    only_unpublished(&yanked, CheckSeverity::Error);
}

// Mutation: any `chore: release` subject read as a bump warns nothing at
// `0.0.9` where a run of that name is not the tag's; a commit of two parents
// taken by its subject alone blocks the merge.
#[test]
fn a_bump_of_another_version_or_a_merge_of_that_subject_begins_no_tag() {
    let r = Repo::new("0.1.0");
    r.commit("chore: release 0.0.9");
    r.push();
    r.tag("v0.1.0");
    let got = findings(r.root(), &published(&[], &[]));
    only_unpublished(&got, CheckSeverity::Warn);
    let r = Repo::new("0.1.0");
    r.git(&["switch", "--quiet", "-c", "side"]);
    r.commit("feat: side");
    r.git(&["switch", "--quiet", "main"]);
    r.git(&["merge", "--quiet", "--no-ff", "-m", "chore: release 0.1.0", "side"]);
    r.push();
    r.tag("v0.1.0");
    let got = findings(r.root(), &published(&[], &[]));
    only_unpublished(&got, CheckSeverity::Warn);
}

// Mutation: the log walked along first parents alone, so a bump a pull request
// landed, reachable only through the second parent of the merge under the tag,
// reads as none and the newest tag warns.
#[test]
fn a_landed_bump_reached_only_through_a_merges_second_parent_begins_the_tag() {
    let r = Repo::new("0.1.0");
    r.git(&["switch", "--quiet", "-c", "bump"]);
    r.commit("chore: release 0.1.0");
    r.git(&["switch", "--quiet", "main"]);
    r.commit("feat: after the fork");
    r.git(&["merge", "--quiet", "--no-ff", "-m", "Merge the release branch", "bump"]);
    r.push();
    r.tag("v0.1.0");
    let got = findings(r.root(), &published(&[], &[]));
    only_unpublished(&got, CheckSeverity::Error);
}

// Mutation: no shallow answer asked, so the bump a clone cut above the tag
// does not hold reads as none, and the newest tag warns.
#[test]
fn a_shallow_clone_keeps_the_block_on_a_newest_tag_no_registry_holds() {
    let r = Repo::new("0.1.0");
    r.commit("chore: release 0.1.0");
    r.commit("docs: after the bump");
    r.push();
    r.tag("v0.1.0");
    let into = tempfile::tempdir().unwrap();
    let url = format!("file://{}", r.bare.path().display());
    let depth = ["clone", "--quiet", "--depth", "1", "--no-single-branch"];
    run(into.path(), &[&depth[..], &[url.as_str(), "m"]].concat());
    let clone = into.path().join("m");
    run(&clone, &["branch", "--quiet", "main", "origin/main"]);
    assert_eq!(
        sh::run(&clone, "git", &["rev-parse", "--is-shallow-repository"])
            .unwrap()
            .stdout
            .trim(),
        "true"
    );
    let got = findings(&clone, &published(&[], &[]));
    let unpublished: Vec<_> = got.iter().filter(|f| f.id == "reg.unpublished").collect();
    assert_eq!(unpublished.len(), 1, "{got:?}");
    assert_eq!(unpublished[0].severity, CheckSeverity::Error, "{got:?}");
    assert!(blocked(&got), "{got:?}");
}
