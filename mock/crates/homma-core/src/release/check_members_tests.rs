//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The check of a repository whose root is a package and whose workspace
//! gained members over its releases, each member read against the tags whose
//! tree holds it.

use super::*;
use crate::release::sh;

/// `<tmp>/m`, a package at the root that names its members in `[workspace]`.
struct Repo {
    _tmp:  tempfile::TempDir,
    root:  std::path::PathBuf,
    _bare: tempfile::TempDir,
}

impl Repo {
    fn root(&self) -> &Path {
        &self.root
    }

    fn git(&self, args: &[&str]) {
        let out = sh::run(self.root(), "git", args).unwrap();
        assert!(out.ok(), "git {}: {}", args.join(" "), out.log());
    }

    /// The root package at `version`, naming `members` as its workspace.
    fn root_at(&self, version: &str, members: &[&str]) {
        let listed: Vec<String> = members.iter().map(|m| format!("\"{m}\"")).collect();
        std::fs::write(
            self.root().join("Cargo.toml"),
            format!(
                "[package]\nname = \"m\"\nversion = \"{version}\"\n\n[workspace]\nmembers = [{}]\n",
                listed.join(", ")
            ),
        )
        .unwrap();
    }

    fn member(&self, name: &str, version: &str) {
        let dir = self.root().join(name);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"{version}\"\n"),
        )
        .unwrap();
    }

    fn commit_all(&self, subject: &str) {
        self.git(&["add", "."]);
        self.git(&["commit", "--quiet", "-m", subject]);
    }

    fn release(&self, tag: &str) {
        self.git(&["push", "--quiet", "origin", "main"]);
        self.git(&["tag", "-a", tag, "-m", tag]);
        self.git(&["push", "--quiet", "origin", &format!("refs/tags/{tag}")]);
    }

    /// Released at `v0.1.0` with no member, then at `v0.1.1` with `m-macros`
    /// added, then `m-core` added on `dev` after the last tag, the tree on `dev`.
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("m");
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
            _bare: bare,
        };
        r.git(&["init", "--quiet", "-b", "main"]);
        r.git(&["config", "user.email", "t@t"]);
        r.git(&["config", "user.name", "t"]);
        r.git(&["config", "tag.gpgsign", "false"]);
        r.git(&["config", "commit.gpgsign", "false"]);
        r.git(&["remote", "add", "origin", r._bare.path().to_str().unwrap()]);
        // what a reader lands on, so the warn rows over it stay quiet
        std::fs::write(r.root().join("README.md"), "x\n").unwrap();
        std::fs::write(r.root().join("LICENSE"), "x\n").unwrap();
        r.root_at("0.1.0", &[]);
        r.commit_all("feat: first");
        r.release("v0.1.0");
        r.root_at("0.1.1", &["m-macros"]);
        r.member("m-macros", "0.1.1");
        r.commit_all("feat: add the macros");
        r.release("v0.1.1");
        r.git(&["switch", "--quiet", "-c", "dev"]);
        r.root_at("0.1.1", &["m-macros", "m-core"]);
        r.member("m-core", "0.1.1");
        r.commit_all("feat: add the core");
        r.git(&["push", "--quiet", "origin", "dev"]);
        r
    }

    fn check(&self, published: &Published) -> Vec<Finding> {
        check(&Inputs {
            root: self.root(),
            repo: "m",
            remote: "origin",
            trunk: "dev",
            release: "main",
            target: None,
            published,
            markers: homma_api::Markers::defaults(),
        })
        .unwrap()
    }
}

fn on_crates_io(rows: &[(&str, &[&str])]) -> Published {
    let mut p = Published::default();
    for (name, versions) in rows {
        p.versions.insert(
            (Registry::CratesIo, (*name).to_string()),
            versions.iter().map(|v| v.parse().unwrap()).collect(),
        );
    }
    p
}

// Mutation: reading every member against every tag, whatever its tree held,
// reports `m-core` at both tags and `m-macros` at `v0.1.0`, where neither
// was in the tree; reading no member at all drops the `m-macros` error at
// `v0.1.1`, the control.
#[test]
fn a_member_is_read_only_against_the_tags_whose_tree_holds_it() {
    let r = Repo::new();
    // the root released both tags, and neither member was ever published
    let p = on_crates_io(&[("m", &["0.1.0", "0.1.1"]), ("m-macros", &[]), ("m-core", &[])]);
    let findings = r.check(&p);
    let unpublished: Vec<&Finding> = findings
        .iter()
        .filter(|f| f.id == "reg.unpublished")
        .collect();
    assert!(
        !unpublished.iter().any(|f| f.message.contains("m-core")),
        "`m-core` is in no tagged tree: {findings:?}"
    );
    assert!(
        !unpublished
            .iter()
            .any(|f| f.message.contains("m-macros") && f.message.contains("v0.1.0")),
        "`m-macros` is not in the tree at `v0.1.0`: {findings:?}"
    );
    assert_eq!(
        unpublished.len(),
        1,
        "`m-macros` at `v0.1.1` and nothing else: {findings:?}"
    );
    assert!(
        unpublished[0].message.contains("`v0.1.1`") && unpublished[0].message.contains("m-macros"),
        "{findings:?}"
    );
    assert_eq!(unpublished[0].severity, CheckSeverity::Error);
    assert!(blocked(&findings));
}
