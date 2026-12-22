//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The check of a repository whose crates came and went over its releases:
//! each crate whose versions are the repository's tags is read against the
//! tags whose tree holds a publishable manifest of its name.

use super::*;
use crate::release::sh;

/// A repository at `<tmp>/<name>` with a bare remote, released on `main`.
pub(super) struct Repo {
    _tmp:  tempfile::TempDir,
    root:  std::path::PathBuf,
    name:  String,
    _bare: tempfile::TempDir,
}

impl Repo {
    pub(super) fn new(name: &str) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join(name);
        std::fs::create_dir_all(&root).unwrap();
        let bare = tempfile::tempdir().unwrap();
        assert!(
            sh::run(bare.path(), "git", &["init", "--quiet", "--bare"])
                .unwrap()
                .ok()
        );
        let r = Repo {
            _tmp: tmp,
            root,
            name: name.to_string(),
            _bare: bare,
        };
        r.git(&["init", "--quiet", "-b", "main"]);
        r.git(&["config", "user.email", "t@t"]);
        r.git(&["config", "user.name", "t"]);
        r.git(&["config", "tag.gpgsign", "false"]);
        r.git(&["config", "commit.gpgsign", "false"]);
        r.git(&["remote", "add", "origin", r._bare.path().to_str().unwrap()]);
        // what a reader lands on, so the warn rows over it stay quiet
        r.write("README.md", "x\n");
        r.write("LICENSE", "x\n");
        r
    }

    fn root(&self) -> &Path {
        &self.root
    }

    /// The bare repository the fixture pushes to.
    pub(super) fn bare(&self) -> &Path {
        self._bare.path()
    }

    fn git(&self, args: &[&str]) {
        let out = sh::run(self.root(), "git", args).unwrap();
        assert!(out.ok(), "git {}: {}", args.join(" "), out.log());
    }

    pub(super) fn write(&self, path: &str, text: &str) {
        let file = self.root().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    fn remove(&self, dir: &str) {
        std::fs::remove_dir_all(self.root().join(dir)).unwrap();
    }

    pub(super) fn commit_all(&self, subject: &str) {
        self.git(&["add", "-A", "."]);
        self.git(&["commit", "--quiet", "-m", subject]);
    }

    /// Push `main` and tag its tip `tag`.
    pub(super) fn release(&self, tag: &str) {
        self.git(&["push", "--quiet", "origin", "main"]);
        self.git(&["tag", "-a", tag, "-m", tag]);
        self.git(&["push", "--quiet", "origin", &format!("refs/tags/{tag}")]);
    }

    /// Branch `dev` off `main`, the tree from here on.
    pub(super) fn dev(&self) {
        self.git(&["switch", "--quiet", "-c", "dev"]);
    }

    pub(super) fn push_dev(&self) {
        self.git(&["push", "--quiet", "origin", "dev"]);
    }

    pub(super) fn check(&self, published: &Published) -> Vec<Finding> {
        self.check_at(self.root(), published)
    }

    /// The check over `root`, a clone of this repository, as it is named here.
    pub(super) fn check_at(&self, root: &Path, published: &Published) -> Vec<Finding> {
        self.try_check_at(root, published).unwrap()
    }

    /// The check over `root` as `check_at` runs it, its error kept.
    pub(super) fn try_check_at(
        &self,
        root: &Path,
        published: &Published,
    ) -> Result<Vec<Finding>, git::GitError> {
        check(&Inputs {
            root,
            repo: &self.name,
            remote: "origin",
            trunk: "dev",
            release: "main",
            target: None,
            published,
            markers: homma_api::Markers::defaults(),
            texts: &homma_api::CommitTexts::default(),
        })
    }
}

/// A member's manifest.
pub(super) fn package(name: &str, version: &str) -> String {
    format!("[package]\nname = \"{name}\"\nversion = \"{version}\"\n")
}

/// A member's manifest inheriting the root's version.
fn inheriting(name: &str) -> String {
    format!("[package]\nname = \"{name}\"\nversion.workspace = true\n")
}

/// A root carrying the version in `[workspace.package]` and no `[package]`.
fn workspace_root(version: &str, members: &[&str]) -> String {
    let listed: Vec<String> = members.iter().map(|m| format!("\"{m}\"")).collect();
    format!(
        "[workspace]\nmembers = [{}]\n\n[workspace.package]\nversion = \"{version}\"\n",
        listed.join(", ")
    )
}

pub(super) fn on_crates_io(rows: &[(&str, &[&str])]) -> Published {
    let mut p = Published::default();
    for (name, versions) in rows {
        p.versions.insert(
            (Registry::CratesIo, (*name).to_string()),
            versions.iter().map(|v| v.parse().unwrap()).collect(),
        );
    }
    p
}

/// Every `reg.unpublished` finding, as its severity and its message.
pub(super) fn unpublished(findings: &[Finding]) -> Vec<(CheckSeverity, String)> {
    findings
        .iter()
        .filter(|f| f.id == "reg.unpublished")
        .map(|f| (f.severity, f.message.clone()))
        .collect()
}

pub(super) fn said(severity: CheckSeverity, tag: &str, name: &str) -> (CheckSeverity, String) {
    (severity, format!("`{tag}` is not on crates-io as {name}"))
}

// Mutation: reading every member against every tag, whatever its tree held,
// reports `m-core` at both tags and `m-macros` at `v0.1.0`, where neither
// was in the tree; reading no member at all drops the `m-macros` error at
// `v0.1.1`, the control.
#[test]
fn a_member_is_read_only_against_the_tags_whose_tree_holds_it() {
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
    r.commit_all("feat: add the core");
    r.push_dev();
    // the root released both tags, and neither member was ever published
    let p = on_crates_io(&[("m", &["0.1.0", "0.1.1"]), ("m-macros", &[]), ("m-core", &[])]);
    let findings = r.check(&p);
    assert_eq!(
        unpublished(&findings),
        [said(CheckSeverity::Error, "v0.1.1", "m-macros")],
        "{findings:?}"
    );
    assert!(blocked(&findings));
}

// Mutation: reading only the packages the registry answered for never reads
// `m-macros`, which the answers leave out, so the release left half done at
// `v0.1.1` goes unreported; reading a package with no answer at every tag
// reports `m-core`, which no tag's tree holds.
#[test]
fn a_package_the_registry_never_answered_for_is_read_against_the_tags_that_hold_it() {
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
    r.commit_all("feat: add the core");
    r.push_dev();
    // the registry answered for the root alone: neither member has an entry
    let p = on_crates_io(&[("m", &["0.1.0", "0.1.1"])]);
    let findings = r.check(&p);
    assert_eq!(
        unpublished(&findings),
        [said(CheckSeverity::Error, "v0.1.1", "m-macros")],
        "{findings:?}"
    );
}

// Mutation: deciding presence by the member's current manifest path finds
// nothing at `crates/a/Cargo.toml` in the tag's tree, and the release left
// half done at `v0.1.0` goes unreported.
#[test]
fn a_member_moved_since_its_tag_is_still_read_at_the_tag() {
    let r = Repo::new("a");
    r.write("Cargo.toml", &workspace_root("0.1.0", &["a"]));
    r.write("a/Cargo.toml", &inheriting("a"));
    r.commit_all("feat: first");
    r.write("CHANGELOG.md", "0.1.0\n");
    r.commit_all("chore: release 0.1.0");
    r.release("v0.1.0");
    r.dev();
    r.remove("a");
    r.write("Cargo.toml", &workspace_root("0.1.0", &["crates/a"]));
    r.write("crates/a/Cargo.toml", &inheriting("a"));
    r.commit_all("refactor: move the crate under crates");
    r.push_dev();
    let findings = r.check(&on_crates_io(&[("a", &[])]));
    assert_eq!(
        unpublished(&findings),
        [said(CheckSeverity::Error, "v0.1.0", "a")],
        "{findings:?}"
    );
}

// Mutation: deciding presence by the member's current manifest path finds
// `a/Cargo.toml` in the tag's tree, where it named `a-old`, and reports
// `a-new` at `v0.1.0`, blocking every release.
#[test]
fn a_directory_renamed_in_place_is_not_read_at_the_tag_as_its_new_name() {
    let r = Repo::new("a");
    r.write("Cargo.toml", &workspace_root("0.1.0", &["a"]));
    r.write("a/Cargo.toml", &inheriting("a-old"));
    r.commit_all("feat: first");
    r.release("v0.1.0");
    r.dev();
    r.write("a/Cargo.toml", &inheriting("a-new"));
    r.commit_all("refactor: rename the crate");
    r.push_dev();
    let p = on_crates_io(&[("a-old", &["0.1.0"]), ("a-new", &[])]);
    let findings = r.check(&p);
    assert_eq!(unpublished(&findings), [], "{findings:?}");
}

// Mutation: deciding presence by the path `Cargo.toml` finds the root
// manifest at `v0.1.0`, where it carried no `[package]`, and warns that
// `m` is not published at it; the error for `m` at `v0.1.1` is the control.
#[test]
fn a_root_manifest_at_a_tag_without_its_package_is_not_read_as_it() {
    let r = Repo::new("m");
    r.write("Cargo.toml", &workspace_root("0.1.0", &["a"]));
    r.write("a/Cargo.toml", &inheriting("a"));
    r.commit_all("feat: first");
    r.release("v0.1.0");
    r.write(
        "Cargo.toml",
        &format!("{}\n{}", inheriting("m"), workspace_root("0.1.1", &["a"])),
    );
    r.commit_all("chore: release 0.1.1");
    r.release("v0.1.1");
    r.dev();
    r.push_dev();
    let p = on_crates_io(&[("a", &["0.1.0", "0.1.1"]), ("m", &[])]);
    let findings = r.check(&p);
    assert_eq!(
        unpublished(&findings),
        [said(CheckSeverity::Error, "v0.1.1", "m")],
        "{findings:?}"
    );
}

// Mutation: reading every crate against every tag, whatever its tree held,
// reports `b` at `v0.1.0` and `c` at both tags; the error for `b` at
// `v0.1.1` is the control.
#[test]
fn a_root_carrying_the_version_in_its_workspace_reads_only_the_members_each_tag_holds() {
    let r = Repo::new("ws");
    r.write("Cargo.toml", &workspace_root("0.1.0", &["crates/*"]));
    r.write("crates/a/Cargo.toml", &inheriting("a"));
    r.commit_all("feat: first");
    r.release("v0.1.0");
    r.write("Cargo.toml", &workspace_root("0.1.1", &["crates/*"]));
    r.write("crates/b/Cargo.toml", &inheriting("b"));
    r.commit_all("chore: release 0.1.1");
    r.release("v0.1.1");
    r.dev();
    r.write("crates/c/Cargo.toml", &inheriting("c"));
    r.commit_all("feat: add c");
    r.push_dev();
    let p = on_crates_io(&[("a", &["0.1.0", "0.1.1"]), ("b", &[]), ("c", &[])]);
    let findings = r.check(&p);
    assert_eq!(
        unpublished(&findings),
        [said(CheckSeverity::Error, "v0.1.1", "b")],
        "{findings:?}"
    );
}

// Mutation: reading the primary by its current manifest path, with nothing
// to find it in the root manifest that carried it, drops the warning at
// `v0.1.0`, a tag the primary was released at as the root's package.
#[test]
fn the_primary_of_a_repository_that_became_virtual_is_read_at_its_older_tags() {
    let r = Repo::new("w");
    r.write("Cargo.toml", &package("w", "0.1.0"));
    r.commit_all("feat: first");
    r.release("v0.1.0");
    r.write("Cargo.toml", "[workspace]\nmembers = [\"crates/w\"]\n");
    r.write("crates/w/Cargo.toml", &package("w", "0.1.1"));
    r.commit_all("refactor: become a workspace");
    r.release("v0.1.1");
    r.dev();
    r.push_dev();
    let findings = r.check(&on_crates_io(&[("w", &["0.1.1"])]));
    assert_eq!(
        unpublished(&findings),
        [said(CheckSeverity::Warn, "v0.1.0", "w")],
        "{findings:?}"
    );
}

// Mutation: reading a rev git cannot read as a tree that holds nothing lists
// no crate at that tag, and a blocking `reg.unpublished` there goes silent;
// a readable rev listing its crate is the control.
#[test]
fn a_rev_git_cannot_read_is_an_error_and_not_a_tree_without_crates() {
    let r = Repo::new("x");
    r.write("Cargo.toml", &package("x", "0.1.0"));
    r.commit_all("feat: first");
    let err = super::super::tree::TreeAt::read(r.root(), "v9.9.9").err();
    assert!(matches!(err, Some(git::GitError::Failed { .. })), "{err:?}");
    let at = super::super::tree::TreeAt::read(r.root(), "HEAD").unwrap();
    let names: Vec<String> = super::super::packages::crates_in(&at)
        .unwrap()
        .into_iter()
        .map(|c| c.name)
        .collect();
    assert_eq!(names, ["x"]);
}

#[test]
fn a_release_toml_that_does_not_read_is_a_blocking_finding_naming_the_file() {
    // Mutation: the check reads such a file as declaring nothing and says
    // nothing of it, though it runs before any plan could refuse it.
    let r = crate::release::lines::tests::Repo::new();
    r.write("t-p/release.toml", "shared-version = [\n");
    r.commit("chore: break the declaration");
    r.git(&["push", "--quiet", "origin", "dev"]);
    let found = check(&Inputs {
        root:      r.root(),
        repo:      "t",
        remote:    "origin",
        trunk:     "dev",
        release:   "main",
        target:    None,
        published: &Published::default(),
        markers:   homma_api::Markers::defaults(),
        texts:     &homma_api::CommitTexts::default(),
    })
    .unwrap();
    let named: Vec<_> = found.iter().filter(|f| f.id == "man.release").collect();
    assert_eq!(named.len(), 1, "{found:?}");
    assert!(named[0].severity.blocks(), "{found:?}");
    assert!(named[0].message.contains("t-p/release.toml"), "{found:?}");
    assert!(blocked(&found));
}
