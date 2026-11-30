//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The lines naming the version, moved by the bump with the manifest, against
//! the crate at 0.1.0 `run_tests.rs` builds.

use super::*;
use crate::release::plan::PlanError;
use crate::release::version_lines::{self, LinesError};

/// The fixture with `files` written and committed on `dev`, and pushed.
fn with(files: &[(&str, &str)]) -> Fixture {
    let f = Fixture::new();
    for (path, text) in files {
        let at = f.root().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    f.git(&["add", "."]);
    f.git(&["commit", "--quiet", "-m", "docs: say how to install"]);
    f.git(&["push", "--quiet", "origin", "dev"]);
    f
}

/// A patch release of `f`, dry or whole, with a green run on its tip.
fn patch(f: &Fixture, dry: bool) -> Result<Result<Released, Plan>, ReleaseError> {
    let tip = f.git(&["rev-parse", "dev"]);
    let runner = Fake(RefCell::new(Vec::new()));
    let forge = Recorder::default();
    let p = published();
    release(
        &setup(&runner, &client(&forge), &p, "dev"),
        f.root(),
        Level::Patch,
        Some(&green_run(&tip)),
        dry,
    )
}

const README: &str = "# x\n\n```toml\nx = \"0.1.0\"\nother = \"0.1.0\"\nmy-x = \"0.1.0\"\n```\n\nBefore 0.1.0 it was `x = \"0.0.9\"`.\n";

#[test]
fn the_bump_commit_moves_the_readme_line_with_the_manifest() {
    // Mutation: a bump writing the manifests alone leaves `x = "0.1.0"` in
    // the tagged readme, one behind the manifest it ships with.
    let f = with(&[("README.md", README)]);
    let done = patch(&f, false).unwrap().unwrap();
    let changed = f.git(&["show", "--name-only", "--format=", &done.bump_sha]);
    assert!(
        changed.lines().any(|l| l == "README.md") && changed.lines().any(|l| l == "Cargo.toml"),
        "{changed}"
    );
    let tagged = f.git(&["show", "v0.1.1:README.md"]);
    assert!(tagged.contains("\nx = \"0.1.1\"\n"), "{tagged}");
    assert!(git::is_clean(f.root()).unwrap());
}

#[test]
fn another_crates_line_and_an_older_version_of_its_own_are_left() {
    // Mutation: a plain replace of `0.1.0` moves `other`, and a match not
    // bounded before it moves `my-x`; one moving any version of `x` rewrites
    // the note naming 0.0.9.
    let f = with(&[("README.md", README)]);
    patch(&f, false).unwrap().unwrap();
    let tagged = f.git(&["show", "v0.1.1:README.md"]);
    assert_eq!(
        format!("{tagged}\n"),
        README.replacen("\nx = \"0.1.0\"", "\nx = \"0.1.1\"", 1)
    );
}

#[test]
fn the_plan_prints_each_line_that_moves() {
    // Mutation: a plan that keeps the lines to itself prints nothing of them.
    let f = with(&[("README.md", README)]);
    let plan = patch(&f, true).unwrap().unwrap_err();
    let printed = plan.to_string();
    assert!(
        printed.contains("lines moving with the version:\n  README.md:4 x 0.1.0 to 0.1.1\n"),
        "{printed}"
    );
    // and the dry run moved nothing
    assert_eq!(
        std::fs::read_to_string(f.root().join("README.md")).unwrap(),
        README
    );
}

#[test]
fn a_configured_pattern_and_file_are_used_over_the_default() {
    // Mutation: the default read anyway moves the readme, and the configured
    // line never matches.
    let f = with(&[
        ("README.md", README),
        ("docs/install.md", "Run `cargo add x@0.1.0`.\n"),
        (
            "release.toml",
            "version-lines = [{ file = \"docs/install.md\", line = \"cargo add {package}@{version}\" }]\n",
        ),
    ]);
    let done = patch(&f, false).unwrap().unwrap();
    assert_eq!(
        f.git(&["show", "v0.1.1:docs/install.md"]),
        "Run `cargo add x@0.1.1`."
    );
    assert_eq!(
        format!("{}\n", f.git(&["show", "v0.1.1:README.md"])),
        README
    );
    let changed = f.git(&["show", "--name-only", "--format=", &done.bump_sha]);
    assert!(!changed.lines().any(|l| l == "README.md"), "{changed}");
}

#[test]
fn a_configured_file_that_is_not_there_refuses_the_plan_and_the_default_missing_does_not() {
    // Mutation: a missing configured file skipped as the default is would
    // release with the line it was set to move unmoved.
    let f = with(&[(
        "release.toml",
        "version-lines = [{ file = \"INSTALL.md\", line = \"{package} = \\\"{version}\\\"\" }]\n",
    )]);
    let tip = f.git(&["rev-parse", "dev"]);
    match patch(&f, true) {
        Err(ReleaseError::Plan(PlanError::VersionLines(LinesError::Missing {
            package,
            file,
        }))) => {
            assert_eq!((package.as_str(), file.as_str()), ("x", "INSTALL.md"));
        },
        other => panic!("{other:?}"),
    }
    assert_eq!(f.git(&["rev-parse", "dev"]), tip);
    // the fixture alone has no readme, and its plan moves no line
    let bare = Fixture::new();
    let plan = patch(&bare, true).unwrap().unwrap_err();
    assert!(plan.version_lines.is_empty());
    assert!(!plan.to_string().contains("lines moving"));
}

#[test]
fn a_pattern_without_one_version_place_refuses_the_plan() {
    // Mutation: a pattern with no `{version}` read as matching nothing would
    // release with the setting silently doing nothing.
    let f = with(&[(
        "release.toml",
        "version-lines = [{ file = \"README.md\", line = \"{package} = latest\" }]\n",
    )]);
    assert!(matches!(
        patch(&f, true),
        Err(ReleaseError::Plan(PlanError::VersionLines(
            LinesError::Pattern { .. }
        )))
    ));
}

#[test]
fn a_rerun_after_a_stop_between_the_lines_and_the_commit_commits_the_readme() {
    // Mutation: a plan keeping only the lines at the old version finds none
    // once a stopped run moved them, and the bump leaves the moved readme out
    // of its commit and in the tree.
    let f = with(&[("README.md", README)]);
    let markers = homma_api::Markers::defaults();
    let planned = || {
        crate::release::plan::plan(f.root(), "x", markers, "dev", Level::Patch, "2026-09-02")
            .unwrap()
    };
    // the stopped run wrote the lines and nothing else
    let first = planned();
    version_lines::apply(f.root(), &first.version_lines).unwrap();
    assert!(!git::is_clean(f.root()).unwrap());
    let again = planned();
    assert!(again.version_lines.is_empty());
    assert_eq!(again.version_files, ["README.md"]);
    let runner = Fake(RefCell::new(Vec::new()));
    let forge = Recorder::default();
    let p = published();
    let sha = step_bump(
        &setup(&runner, &client(&forge), &p, "dev"),
        f.root(),
        &again,
        None,
    )
    .unwrap();
    let changed = f.git(&["show", "--name-only", "--format=", &sha]);
    assert!(changed.lines().any(|l| l == "README.md"), "{changed}");
    assert!(
        f.git(&["show", "dev:README.md"])
            .contains("\nx = \"0.1.1\"\n")
    );
    assert!(git::is_clean(f.root()).unwrap());
}

#[test]
fn a_configured_file_with_a_space_or_a_byte_outside_ascii_in_its_name_is_committed_with_the_bump() {
    // Mutation: the files read off `git status --porcelain` unseparated, which
    // quotes such a name, so the moved file matches none and is left out of
    // the commit and dirty in the tree.
    let entry = |file: &str| {
        format!("{{ file = \"{file}\", line = \"{{package}} = \\\"{{version}}\\\"\" }}")
    };
    let declaration = format!(
        "version-lines = [{}, {}]\n",
        entry("docs/install guide.md"),
        entry("docs/asennus-ä.md")
    );
    let f = with(&[
        ("release.toml", declaration.as_str()),
        ("docs/install guide.md", README),
        ("docs/asennus-ä.md", README),
    ]);
    let done = patch(&f, false).unwrap().unwrap();
    let changed = f.git(&["show", "-z", "--name-only", "--format=", &done.bump_sha]);
    let changed: Vec<&str> = changed.split('\0').collect();
    assert!(changed.contains(&"docs/install guide.md"), "{changed:?}");
    assert!(changed.contains(&"docs/asennus-ä.md"), "{changed:?}");
    for file in ["docs/install guide.md", "docs/asennus-ä.md"] {
        let tagged = f.git(&["show", &format!("v0.1.1:{file}")]);
        assert!(tagged.contains("\nx = \"0.1.1\"\n"), "{file}: {tagged}");
    }
    assert!(git::is_clean(f.root()).unwrap());
}
