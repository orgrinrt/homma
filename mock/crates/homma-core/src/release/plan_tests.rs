//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The plan, against temporary repositories.

use homma_api::Level;

use super::*;
use crate::release::sh;

fn repo(version: &str) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let g = |args: &[&str]| {
        let out = sh::run(d.path(), "git", args).unwrap();
        assert!(out.ok(), "{}", out.log());
    };
    g(&["init", "--quiet", "-b", "main"]);
    g(&["config", "user.email", "t@t"]);
    g(&["config", "user.name", "t"]);
    g(&["config", "tag.gpgsign", "false"]);
    g(&["config", "commit.gpgsign", "false"]);
    std::fs::write(
        d.path().join("Cargo.toml"),
        format!("[package]\nname = \"x\"\nversion = \"{version}\"\n"),
    )
    .unwrap();
    g(&["add", "."]);
    g(&["commit", "--quiet", "-m", "feat: first"]);
    d
}

fn commit(d: &Path, subject: &str) {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::fs::write(d.join(format!("f{n}")), "x").unwrap();
    for args in [vec!["add", "."], vec!["commit", "--quiet", "-m", subject]] {
        assert!(sh::run(d, "git", &args).unwrap().ok());
    }
}

#[test]
fn a_first_release_carries_the_whole_history_and_bumps_from_the_manifest() {
    let d = repo("0.1.0");
    commit(d.path(), "fix: two");
    let p = plan(
        d.path(),
        "x",
        &Markers::default(),
        "HEAD",
        Level::Patch,
        "2026-09-02",
    )
    .unwrap();
    assert_eq!(p.last_tag, None);
    assert_eq!(p.commits.len(), 2);
    assert_eq!(p.commits[0].subject, "fix: two");
    assert_eq!(p.next, Version::new(0, 1, 1));
    assert_eq!(p.tag, "v0.1.1");
    assert!(p.changelog.starts_with("## 0.1.1 (2026-09-02)\n"));
    assert!(p.changelog.contains("### feat"));
    assert!(p.changelog.contains("### fix"));
    assert_eq!(p.publishes, vec![(
        Registry::CratesIo,
        "x".to_string(),
        Version::new(0, 1, 1)
    )]);
    let shown = p.to_string();
    assert!(shown.contains("no release tag yet"));
    assert!(shown.contains("x 0.1.1 to crates-io"));
}

#[test]
fn commits_are_counted_from_the_newest_tag_and_the_tag_follows_the_convention() {
    let d = repo("0.1.0");
    assert!(
        sh::run(d.path(), "git", &["tag", "-a", "0.1.0", "-m", "0.1.0"])
            .unwrap()
            .ok()
    );
    commit(d.path(), "feat: later");
    let p = plan(
        d.path(),
        "x",
        &Markers::default(),
        "HEAD",
        Level::Minor,
        "d",
    )
    .unwrap();
    assert_eq!(p.last_tag.as_deref(), Some("0.1.0"));
    assert_eq!(p.commits.len(), 1);
    assert_eq!(p.next, Version::new(0, 2, 0));
    assert_eq!(p.tag, "0.2.0", "bare tags stay bare");
    assert!(p.to_string().contains("since `0.1.0`"));
}

#[test]
fn a_manifest_off_the_level_refuses_and_one_at_the_level_is_the_release() {
    let d = repo("0.1.0");
    assert!(
        sh::run(d.path(), "git", &["tag", "-a", "v0.1.0", "-m", "v0.1.0"])
            .unwrap()
            .ok()
    );
    std::fs::write(
        d.path().join("Cargo.toml"),
        "[package]\nname = \"x\"\nversion = \"0.1.1\"\n",
    )
    .unwrap();
    assert!(
        sh::run(d.path(), "git", &[
            "commit",
            "--quiet",
            "-am",
            "chore: bump"
        ])
        .unwrap()
        .ok()
    );
    // 0.1.1 is what a patch makes of v0.1.0, and not what a major makes
    let err = plan(
        d.path(),
        "x",
        &Markers::default(),
        "HEAD",
        Level::Major,
        "d",
    )
    .unwrap_err();
    assert!(
        matches!(&err, PlanError::OffLevel(o)
            if o.manifest == Version::new(0, 1, 1) && o.next == Version::new(0, 2, 0)),
        "{err}"
    );
    assert!(err.to_string().contains("0.1.1"));
    assert!(err.to_string().contains("0.2.0"));
    assert!(
        err.to_string().contains("pick the level"),
        "above the tag a level may make the manifest's version: {err}"
    );
    // below the tag no level makes it, and the message does not offer one
    std::fs::write(
        d.path().join("Cargo.toml"),
        "[package]\nname = \"x\"\nversion = \"0.0.9\"\n",
    )
    .unwrap();
    commit(d.path(), "chore: back too far");
    let err = plan(
        d.path(),
        "x",
        &Markers::default(),
        "HEAD",
        Level::Patch,
        "d",
    )
    .unwrap_err();
    assert!(matches!(&err, PlanError::OffLevel(_)), "{err}");
    assert!(
        err.to_string().contains("behind the last tag 0.1.0"),
        "{err}"
    );
    assert!(!err.to_string().contains("pick the level"), "{err}");
    // and back at what a patch makes of the tag
    std::fs::write(
        d.path().join("Cargo.toml"),
        "[package]\nname = \"x\"\nversion = \"0.1.1\"\n",
    )
    .unwrap();
    commit(d.path(), "chore: at the level");
    let p = plan(
        d.path(),
        "x",
        &Markers::default(),
        "HEAD",
        Level::Patch,
        "d",
    )
    .unwrap();
    assert_eq!(
        p.next,
        Version::new(0, 1, 1),
        "already at the level's version, so that is the release"
    );
    std::fs::write(
        d.path().join("Cargo.toml"),
        "[package]\nname = \"x\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    assert!(
        sh::run(d.path(), "git", &[
            "commit",
            "--quiet",
            "-am",
            "chore: back"
        ])
        .unwrap()
        .ok()
    );
    let p = plan(
        d.path(),
        "x",
        &Markers::default(),
        "HEAD",
        Level::Major,
        "d",
    )
    .unwrap();
    assert_eq!(p.next, Version::new(0, 2, 0), "a major on 0.x is a minor");
}

#[test]
fn a_tree_without_a_manifest_is_not_plannable() {
    let d = tempfile::tempdir().unwrap();
    assert!(sh::run(d.path(), "git", &["init", "--quiet"]).unwrap().ok());
    assert!(matches!(
        plan(
            d.path(),
            "x",
            &Markers::default(),
            "HEAD",
            Level::Patch,
            "d"
        ),
        Err(PlanError::NoManifest(_))
    ));
}

/// A repository whose root package declares a built file of the package `eng`
/// in the cargo workspace `mock`, committed.
fn repo_declaring(declaration: &str) -> tempfile::TempDir {
    let d = repo("0.1.0");
    let put = |path: &str, text: &str| {
        let full = d.path().join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    };
    put(
        "Cargo.toml",
        &format!(
            "[package]\nname = \"x\"\nversion = \"0.1.0\"\n\n[[package.metadata.homma.built]]\n{declaration}"
        ),
    );
    put("mock/Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n");
    put(
        "mock/crates/eng/Cargo.toml",
        "[package]\nname = \"eng\"\nversion = \"0.1.0\"\n",
    );
    put("mock/crates/eng/src/main.rs", "fn main() {}\n");
    commit(d.path(), "feat: declare the built file");
    d
}

const DECLARED: &str =
    "dir = \"mock\"\npackage = \"eng\"\nbin = \"eng\"\npin_key = \"eng_built\"\n";

#[test]
fn the_plan_names_each_built_file_the_repository_declares() {
    // fails where the plan leaves the declarations out of its value or its text
    let d = repo_declaring(DECLARED);
    let p = plan(
        d.path(),
        "x",
        &Markers::default(),
        "HEAD",
        Level::Patch,
        "d",
    )
    .unwrap();
    assert_eq!(p.built.len(), 1);
    assert_eq!(p.built[0].bin, "eng");
    let shown = p.to_string();
    assert!(shown.contains("builds and checks"), "{shown}");
    assert!(
        shown.contains("`eng` of `eng` in `mock`, pinned as `eng_built`"),
        "{shown}"
    );
}

#[test]
fn a_declaration_that_is_refused_refuses_the_plan() {
    // fails where the plan reads no declaration, so a dry run would pass a release that cannot build
    let d = repo_declaring(&DECLARED.replace("eng_built", ""));
    let err = plan(
        d.path(),
        "x",
        &Markers::default(),
        "HEAD",
        Level::Patch,
        "d",
    )
    .unwrap_err();
    assert!(matches!(err, PlanError::Built(_)), "{err}");
    assert!(
        err.to_string().contains("`pin_key` is missing or empty"),
        "{err}"
    );
}

#[test]
fn a_declaration_that_is_refused_refuses_the_plan_that_keeps_the_repositorys_own_lines() {
    // Mutation: the declarations read after the return of the plan that keeps the repository's
    // own lines, or not read there, plans here and the malformed declaration passes.
    let r = crate::release::lines::tests::Repo::new();
    let root = std::fs::read_to_string(r.root().join("Cargo.toml")).unwrap();
    r.write(
        "Cargo.toml",
        &format!(
            "{root}\n[[package.metadata.homma.built]]\ndir = \"mock\"\npackage = \"eng\"\nbin = \"eng\"\n"
        ),
    );
    let err = r.plan(Aim::OwnLines).unwrap_err();
    assert!(matches!(err, PlanError::Built(_)), "{err}");
    assert!(
        err.to_string().contains("`pin_key` is missing or empty"),
        "{err}"
    );
    // control: the same repository with no declaration plans, building nothing
    r.write("Cargo.toml", &root);
    let p = r.plan(Aim::OwnLines).unwrap();
    assert!(p.built.is_empty());
}

#[test]
fn a_repository_declaring_none_plans_with_no_built_file_and_says_nothing_of_one() {
    // fails where an empty list of declarations prints a heading
    let d = repo("0.1.0");
    let p = plan(
        d.path(),
        "x",
        &Markers::default(),
        "HEAD",
        Level::Patch,
        "d",
    )
    .unwrap();
    assert!(p.built.is_empty());
    assert!(!p.to_string().contains("builds and checks"));
}

/// The plan of a patch release of a repository with a dozen commits since nothing, under `max`.
fn within(max: u64) -> Result<Plan, PlanError> {
    let d = repo("0.1.0");
    for i in 0 .. 12 {
        commit(d.path(), &format!("fix: change number {i}"));
    }
    let max = NonZeroU64::new(max).unwrap();
    plan_within(
        d.path(),
        "x",
        &Markers::default(),
        "HEAD",
        Level::Patch,
        "2026-09-02",
        max,
    )
}

#[test]
fn a_plan_over_the_bound_says_the_body_is_cut() {
    // fails where the plan prints nothing of a cut, or says it of a block that fits
    let fits = within(100_000).unwrap().to_string();
    assert!(!fits.contains("is cut"), "{fits}");
    let plan = within(300).unwrap();
    let (tag, body) = plan.bodies().unwrap().remove(0);
    assert!(body.cut && body.text.len() <= 300);
    let said = format!(
        "the forge release body of `{tag}` is cut at {} of 300 bytes",
        body.text.len()
    );
    let shown = plan.to_string();
    assert!(shown.contains(&said), "{shown}");
}

#[test]
fn a_bound_that_cannot_hold_the_heading_and_the_closing_line_refuses_the_plan() {
    // fails where the plan is made and the bound is met only when the release body is
    let heading = "## 0.1.1 (2026-09-02)".len();
    let needs = heading + 2 + "The whole block is in `CHANGELOG.md` at `v0.1.1`.".len();
    let err = within(needs as u64 - 1).unwrap_err();
    assert!(
        matches!(&err, PlanError::Body(e) if e.needs == needs as u64),
        "{err}"
    );
    assert!(
        err.to_string().contains("body_max_bytes"),
        "the refusal names the key: {err}"
    );
    assert!(
        within(needs as u64).is_ok(),
        "the bound that holds the two is no refusal"
    );
}

#[test]
fn each_tags_cut_body_in_a_plan_names_the_changelog_file_of_its_own_line() {
    // fails where the plan makes a body of a member on a line of its own, or of the repo's, with
    // the other's file named in the line that closes it
    let r = crate::release::lines::tests::Repo::new();
    for i in 0 .. 6 {
        r.write("lib.rs", &format!("// t, changed {i}\n"));
        r.commit(&format!("fix: root change number {i}"));
        r.write("t-p/lib.rs", &format!("// p, changed {i}\n"));
        r.commit(&format!("feat: member change number {i}"));
    }
    let max = NonZeroU64::new(200).unwrap();
    let plan = plan_within(
        r.root(),
        "t",
        Markers::defaults(),
        "dev",
        Level::Patch,
        "2026-11-28",
        max,
    )
    .unwrap();
    let bodies = plan.bodies().unwrap();
    let tags: Vec<&str> = bodies.iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(tags, ["v0.1.1", "t-p-v0.0.1-rc.1"]);
    for (tag, file) in [("v0.1.1", "CHANGELOG.md"), ("t-p-v0.0.1-rc.1", "t-p/CHANGELOG.md")] {
        let (_, body) = bodies.iter().find(|(t, _)| t == tag).unwrap();
        assert!(body.cut && body.text.len() <= 200, "{}", body.text);
        assert!(
            body.text
                .ends_with(&format!("The whole block is in `{file}` at `{tag}`.")),
            "{}",
            body.text
        );
        let said = format!(
            "the forge release body of `{tag}` is cut at {} of 200 bytes",
            body.text.len()
        );
        let shown = plan.to_string();
        assert!(shown.contains(&said), "{shown}");
    }
}
