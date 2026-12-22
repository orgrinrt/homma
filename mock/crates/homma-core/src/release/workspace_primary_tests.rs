//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! A virtual workspace with no member named as the repository: the primary is
//! read off the dependency edges. The fixture is the repository `hopea`, three
//! publishable members at one pre-release, `hopea-lang` pinning `hopea-core`
//! and `hopea-lex` exactly, and no tag yet.

use homma_api::{Markers, RepoKind, Version};

use super::*;
use crate::release::check::{self, Published};
use crate::release::plan::{self, PlanError};
use crate::release::registry::Registry;
use crate::release::sh;

struct Repo {
    work:  tempfile::TempDir,
    _bare: tempfile::TempDir,
}

impl Repo {
    fn root(&self) -> &Path {
        self.work.path()
    }

    fn git(&self, args: &[&str]) {
        let out = sh::run(self.root(), "git", args).unwrap();
        assert!(out.ok(), "git {}: {}", args.join(" "), out.log());
    }

    fn write(&self, path: &str, text: &str) {
        let p = self.root().join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    /// The member `name` at `0.0.1-rc.1`, with `rest` after its `[package]`.
    fn member(&self, name: &str, rest: &str) {
        self.write(
            &format!("crates/{name}/Cargo.toml"),
            &format!(
                "[package]\nname = \"{name}\"\nversion = \"0.0.1-rc.1\"\nedition = \"2024\"\n{rest}"
            ),
        );
        self.write(&format!("crates/{name}/src/lib.rs"), "// lib\n");
    }

    fn commit(&self, subject: &str) {
        self.git(&["add", "."]);
        self.git(&["commit", "--quiet", "-m", subject]);
    }

    /// Committed on `main`, pushed, the tree on `dev`.
    fn new() -> Self {
        let work = tempfile::tempdir().unwrap();
        let bare = tempfile::tempdir().unwrap();
        assert!(
            sh::run(bare.path(), "git", &["init", "--quiet", "--bare"])
                .unwrap()
                .ok()
        );
        let r = Repo {
            work,
            _bare: bare,
        };
        r.git(&["init", "--quiet", "-b", "main"]);
        r.git(&["config", "user.email", "t@t"]);
        r.git(&["config", "user.name", "t"]);
        r.git(&["config", "tag.gpgsign", "false"]);
        r.git(&["config", "commit.gpgsign", "false"]);
        r.git(&["remote", "add", "origin", r._bare.path().to_str().unwrap()]);
        r.write(
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/*\"]\nresolver = \"3\"\n\n[workspace.package]\nedition = \"2024\"\n",
        );
        r.member("hopea-core", "");
        r.member("hopea-lex", "");
        r.member(
            "hopea-lang",
            "\n[dependencies]\nhopea-core = { version = \"=0.0.1-rc.1\", path = \"../hopea-core\" }\nhopea-lex = { version = \"=0.0.1-rc.1\", path = \"../hopea-lex\" }\n",
        );
        r.write("README.md", "x\n");
        r.write("LICENSE", "x\n");
        r.commit("feat: first");
        r.git(&["push", "--quiet", "origin", "main"]);
        r.git(&["switch", "--quiet", "-c", "dev"]);
        r.git(&["push", "--quiet", "origin", "dev"]);
        r
    }

    fn layout(&self, repo: &str) -> Result<Layout, NoPrimary> {
        layout(self.root(), RepoKind::Crate, repo)
    }

    fn plan(&self, repo: &str) -> Result<plan::Plan, PlanError> {
        plan::plan(
            self.root(),
            repo,
            Markers::defaults(),
            "dev",
            v("0.0.1-rc.1"),
            "2026-11-30",
        )
    }
}

fn v(s: &str) -> Version {
    s.parse().unwrap()
}

fn primary_of(layout: &Layout) -> (&str, Vec<&str>) {
    match layout {
        Layout::Set {
            primary,
            riders,
        } => {
            (
                &primary.name,
                riders.iter().map(|r| r.name.as_str()).collect(),
            )
        },
        Layout::Single => panic!("a virtual workspace read as a single version"),
    }
}

#[test]
fn the_member_nothing_else_depends_on_is_the_primary() {
    // Mutation: the second arm left as "the one publishable member", which refuses three.
    let r = Repo::new();
    let layout = r.layout("hopea").unwrap();
    assert_eq!(
        primary_of(&layout),
        ("hopea-lang", vec!["hopea-core", "hopea-lex"])
    );
}

#[test]
fn a_workspace_of_three_with_none_named_as_the_repo_plans_its_first_release() {
    // Mutation: the plan refusing on the layout, or the tag named by the crate.
    let r = Repo::new();
    let p = r.plan("hopea").unwrap();
    assert_eq!(p.current, v("0.0.1-rc.1"));
    assert_eq!(p.next, v("0.0.1-rc.1"));
    assert_eq!(
        p.tag, "v0.0.1-rc.1",
        "a first tag carries the `v` and no crate name"
    );
    assert_eq!(p.publishes, vec![
        (
            Registry::CratesIo,
            "hopea-core".to_string(),
            v("0.0.1-rc.1")
        ),
        (Registry::CratesIo, "hopea-lex".to_string(), v("0.0.1-rc.1")),
        (
            Registry::CratesIo,
            "hopea-lang".to_string(),
            v("0.0.1-rc.1")
        ),
    ]);
    let shown = p.to_string();
    assert!(
        shown.contains("`hopea-lang` 0.0.1-rc.1 becomes 0.0.1-rc.1"),
        "{shown}"
    );
    assert!(
        shown.contains("`hopea-core` is new at 0.0.1-rc.1"),
        "{shown}"
    );
    assert!(
        shown.contains("`hopea-lex` is new at 0.0.1-rc.1"),
        "{shown}"
    );
}

#[test]
fn the_check_finds_no_primary_missing() {
    // Mutation: the check reading the layout by the old rule while the plan reads the new.
    let r = Repo::new();
    let findings = check::check(&check::Inputs {
        root:      r.root(),
        repo:      "hopea",
        remote:    "origin",
        trunk:     "dev",
        release:   "main",
        target:    Some(v("0.0.1-rc.1").into()),
        published: &Published::default(),
        markers:   Markers::defaults(),
        texts:     &homma_api::CommitTexts::default(),
    })
    .unwrap();
    assert!(
        !findings.iter().any(|f| f.id == "man.primary"),
        "{findings:?}"
    );
}

#[test]
fn a_member_named_as_the_repo_stays_the_primary_though_another_depends_on_it() {
    // Mutation: the dependency edges read before the name.
    let r = Repo::new();
    let layout = r.layout("hopea-core").unwrap();
    assert_eq!(
        primary_of(&layout),
        ("hopea-core", vec!["hopea-lang", "hopea-lex"])
    );
}

#[test]
fn a_dev_dependency_is_no_edge() {
    // Mutation: `[dev-dependencies]` read as an edge, so nothing is left on top.
    let r = Repo::new();
    r.member(
        "hopea-core",
        "\n[dev-dependencies]\nhopea-lang = { path = \"../hopea-lang\" }\n",
    );
    let layout = r.layout("hopea").unwrap();
    assert_eq!(primary_of(&layout).0, "hopea-lang");
}

#[test]
fn a_dependency_renamed_by_package_is_an_edge() {
    // Mutation: the edge read by the dependency's key rather than its `package`.
    let r = Repo::new();
    r.member(
        "hopea-lang",
        "\n[dependencies]\ncore = { package = \"hopea-core\", version = \"=0.0.1-rc.1\", path = \"../hopea-core\" }\n\n[build-dependencies]\nhopea-lex = { version = \"=0.0.1-rc.1\", path = \"../hopea-lex\" }\n",
    );
    let layout = r.layout("hopea").unwrap();
    assert_eq!(primary_of(&layout).0, "hopea-lang");
}

#[test]
fn two_members_nothing_depends_on_refuse_and_say_what_to_set() {
    // Mutation: the first of the two taken, or a refusal that names no remedy.
    let r = Repo::new();
    r.member("hopea-tool", "");
    let err = r.layout("hopea").unwrap_err();
    let said = err.to_string();
    for name in ["hopea-core", "hopea-lex", "hopea-lang", "hopea-tool"] {
        assert!(said.contains(name), "{said}");
    }
    assert!(
        said.contains("`hopea-lang`, `hopea-tool`"),
        "the tops, named apart: {said}"
    );
    assert!(
        said.contains("`hopea`"),
        "the name that would settle it: {said}"
    );
    assert!(
        said.contains("shared-version = false"),
        "the key that would settle it: {said}"
    );
    assert!(said.contains("release.toml"), "where the key goes: {said}");
    let err = r.plan("hopea").unwrap_err();
    assert!(matches!(err, PlanError::Layout(_)), "{err}");
}

#[test]
fn a_member_on_a_line_of_its_own_does_not_compete_for_the_primary() {
    // Mutation: own lines offered by the second arm, so the remedy the refusal names does nothing.
    let r = Repo::new();
    r.member("hopea-tool", "");
    r.write("crates/hopea-tool/release.toml", "shared-version = false\n");
    let layout = r.layout("hopea").unwrap();
    assert_eq!(primary_of(&layout).0, "hopea-lang");
    r.commit("feat: a tool on its own line");
    let p = r.plan("hopea").unwrap();
    assert_eq!(p.tag, "v0.0.1-rc.1");
    assert_eq!(p.lines.len(), 1, "{p}");
    assert_eq!(p.lines[0].tag, "hopea-tool-v0.0.1-rc.1");
}

#[test]
fn a_workspace_with_no_publishable_member_refuses_naming_none() {
    // Mutation: an empty set read as a primary-less release.
    let r = Repo::new();
    for name in ["hopea-core", "hopea-lex", "hopea-lang"] {
        r.member(name, "publish = false\n");
    }
    let said = r.layout("hopea").unwrap_err().to_string();
    assert!(said.contains("none"), "{said}");
}
