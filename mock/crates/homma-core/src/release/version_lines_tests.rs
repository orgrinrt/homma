//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The packages whose lines move, the match on a line and the write of a
//! planned line, against a directory.

use homma_api::Markers;

use super::*;
use crate::release::{kind, workspace};

fn v(s: &str) -> Version {
    s.parse().unwrap()
}

fn x() -> Vec<Moving> {
    vec![Moving {
        name: "x".into(),
        dir:  ".".into(),
    }]
}

/// A directory holding each of `files`.
fn dir(files: &[(&str, &str)]) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    for (path, text) in files {
        let at = d.path().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    d
}

/// The names `moving` gives for the repo at `root`, released as `repo`.
fn moving_in(root: &Path, repo: &str) -> Vec<String> {
    let k = kind::detect(root, Markers::defaults()).unwrap();
    let layout = workspace::layout(root, k, repo).unwrap();
    moving(root, k, &layout)
        .unwrap()
        .into_iter()
        .map(|m| format!("{} in {}", m.name, m.dir))
        .collect()
}

const MEMBER: &str = "[package]\nname = \"{}\"\nversion = \"0.1.0\"\n";

fn member(name: &str) -> String {
    MEMBER.replace("{}", name)
}

#[test]
fn a_virtual_workspace_moves_its_primary_and_not_a_rider_at_the_same_version() {
    // Mutation: picking by a version equal to the release's moves the rider's
    // readme though the bump never writes the rider's manifest.
    let d = dir(&[
        ("Cargo.toml", "[workspace]\nmembers = [\"p\", \"r\"]\n"),
        (
            "p/Cargo.toml",
            "[package]\nname = \"p\"\nversion = \"0.1.0\"\n\n[dependencies]\nr = { path = \"../r\", version = \"0.1.0\" }\n",
        ),
        ("r/Cargo.toml", &member("r")),
    ]);
    assert_eq!(moving_in(d.path(), "p"), ["p in p"]);
}

#[test]
fn a_member_inheriting_the_workspace_version_moves_and_one_with_its_own_literal_stays() {
    // Mutation: a member whose literal version equals the root's moved too,
    // its readme ahead of a manifest the bump left.
    let d = dir(&[
        (
            "Cargo.toml",
            "[package]\nname = \"t\"\nversion.workspace = true\n\n[workspace]\nmembers = [\"a\", \"b\"]\n\n[workspace.package]\nversion = \"0.1.0\"\n",
        ),
        (
            "a/Cargo.toml",
            "[package]\nname = \"a\"\nversion.workspace = true\n",
        ),
        ("b/Cargo.toml", &member("b")),
    ]);
    assert_eq!(moving_in(d.path(), "t"), ["t in .", "a in a"]);
}

#[test]
fn a_member_inherits_by_an_inline_table_too_and_not_by_workspace_false() {
    // Mutation: inheritance read off the dotted key's spelling alone, or off
    // the key being there whatever it holds.
    let d = dir(&[
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"a\", \"b\", \"c\"]\n\n[workspace.package]\nversion = \"0.1.0\"\n",
        ),
        (
            "a/Cargo.toml",
            "[package]\nname = \"a\"\nversion = { workspace = true }\n",
        ),
        (
            "b/Cargo.toml",
            "[package]\nname = \"b\"\nversion.workspace = false\n",
        ),
        (
            "c/Cargo.toml",
            "[package]\nname = \"c\"\n\n[package.version]\nworkspace = true\n",
        ),
    ]);
    let k = kind::detect(d.path(), Markers::defaults()).unwrap();
    let names: Vec<String> = moving(d.path(), k, &Layout::Single)
        .unwrap()
        .into_iter()
        .map(|m| m.name)
        .collect();
    assert_eq!(names, ["a", "c"]);
}

#[test]
fn a_root_package_with_a_literal_beside_a_workspace_version_stays() {
    // Mutation: the root's own package moved because it is the root, though
    // the bump writes `[workspace.package] version` and not its literal.
    let d = dir(&[
        (
            "Cargo.toml",
            "[package]\nname = \"t\"\nversion = \"0.1.0\"\n\n[workspace]\nmembers = [\"a\"]\n\n[workspace.package]\nversion = \"0.1.0\"\n",
        ),
        (
            "a/Cargo.toml",
            "[package]\nname = \"a\"\nversion.workspace = true\n",
        ),
    ]);
    assert_eq!(moving_in(d.path(), "t"), ["a in a"]);
}

#[test]
fn a_root_package_moves_alone_and_a_member_on_its_own_line_stays() {
    // Mutation: the members at the root's version moved with it, the own
    // line's among them.
    let d = dir(&[
        (
            "Cargo.toml",
            "[package]\nname = \"t\"\nversion = \"0.1.0\"\n\n[workspace]\nmembers = [\"s\", \"o\"]\n",
        ),
        ("s/Cargo.toml", &member("s")),
        ("o/Cargo.toml", &member("o")),
        ("o/release.toml", "shared-version = false\n"),
    ]);
    assert_eq!(moving_in(d.path(), "t"), ["t in ."]);
}

#[test]
fn a_member_on_its_own_line_inheriting_stays() {
    // Mutation: an own line inheriting the workspace version moved with the
    // repo's, though its line is bumped by hand.
    let d = dir(&[
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"a\", \"o\"]\n\n[workspace.package]\nversion = \"0.1.0\"\n",
        ),
        (
            "a/Cargo.toml",
            "[package]\nname = \"a\"\nversion.workspace = true\n",
        ),
        (
            "o/Cargo.toml",
            "[package]\nname = \"o\"\nversion.workspace = true\n",
        ),
        ("o/release.toml", "shared-version = false\n"),
    ]);
    assert_eq!(moving_in(d.path(), "a"), ["a in a"]);
}

#[test]
fn the_jsr_and_npm_names_move_at_the_root() {
    // Mutation: a deno package's lines left, its names never asked for.
    let d = dir(&[
        (
            "deno.json",
            "{ \"name\": \"@s/x\", \"version\": \"0.1.0\" }\n",
        ),
        ("package.json", "{ \"name\": \"x-npm\" }\n"),
    ]);
    assert_eq!(moving_in(d.path(), "x"), ["@s/x in .", "x-npm in ."]);
}

#[test]
fn a_manifest_already_at_the_next_version_moves_no_line() {
    // Mutation: a plan at the version it releases moving lines anyway would
    // commit a readme with no bump beside it.
    let d = dir(&[
        (
            "Cargo.toml",
            "[package]\nname = \"x\"\nversion = \"0.1.1\"\n",
        ),
        ("README.md", "x = \"0.1.0\"\n"),
    ]);
    let g = |args: &[&str]| assert!(crate::release::sh::run(d.path(), "git", args).unwrap().ok());
    g(&["init", "--quiet", "-b", "main"]);
    g(&["config", "user.email", "t@t"]);
    g(&["config", "user.name", "t"]);
    g(&["config", "commit.gpgsign", "false"]);
    g(&["config", "tag.gpgsign", "false"]);
    g(&["add", "."]);
    g(&["commit", "--quiet", "-m", "feat: first"]);
    g(&["tag", "-a", "v0.1.0", "-m", "v0.1.0"]);
    let p = crate::release::plan::plan(
        d.path(),
        "x",
        Markers::defaults(),
        "HEAD",
        homma_api::Level::Patch,
        "2026-11-30",
    )
    .unwrap();
    assert_eq!(p.current, p.next);
    assert!(p.version_lines.is_empty() && p.version_files.is_empty());
}

#[test]
fn a_match_is_bounded_before_by_a_name_and_after_by_a_version() {
    // Mutation: an unbounded find takes the suffix of a longer name and the
    // prefix of a pre-release.
    assert_eq!(bounded("x = \"0.1.0\"", "x = \"0.1.0\""), vec![0]);
    assert!(bounded("my-x = \"0.1.0\"", "x = \"0.1.0\"").is_empty());
    assert!(bounded("my_x = \"0.1.0\"", "x = \"0.1.0\"").is_empty());
    assert!(bounded("cargo add x@0.1.0-rc.1", "x@0.1.0").is_empty());
    assert!(bounded("cargo add x@0.1.0.1", "x@0.1.0").is_empty());
    assert_eq!(bounded("cargo add x@0.1.0`", "x@0.1.0"), vec![10]);
    assert_eq!(
        replace_bounded("x@0.1.0 or x@0.1.0-rc.1", "x@0.1.0", "x@0.1.1"),
        "x@0.1.1 or x@0.1.0-rc.1"
    );
}

#[test]
fn a_line_already_moved_is_not_moved_again_and_its_file_is_still_kept() {
    // Mutation: an apply that writes the planned line whatever it holds would
    // move a line a stopped run already moved; a plan keeping only the lines
    // at the old version would lose the file a stopped run moved.
    let d = dir(&[("README.md", "x = \"0.1.0\"\r\nend\n")]);
    let first = planned(d.path(), &x(), &v("0.1.0"), &v("0.1.1")).unwrap();
    assert_eq!(first.moved.len(), 1);
    assert_eq!(first.moved[0].to_string(), "README.md:1 x 0.1.0 to 0.1.1");
    assert_eq!(first.files, ["README.md"]);
    assert_eq!(apply(d.path(), &first.moved).unwrap(), ["README.md"]);
    // the line ending is kept
    assert_eq!(
        std::fs::read_to_string(d.path().join("README.md")).unwrap(),
        "x = \"0.1.1\"\r\nend\n"
    );
    assert!(apply(d.path(), &first.moved).unwrap().is_empty());
    let again = planned(d.path(), &x(), &v("0.1.0"), &v("0.1.1")).unwrap();
    assert!(again.moved.is_empty());
    assert_eq!(again.files, ["README.md"]);
}

#[test]
fn a_file_above_the_package_is_named_from_the_root_as_git_names_it() {
    // Mutation: the `..` left in the name, which a resumed run never finds among the files git
    // says are modified.
    let d = dir(&[
        ("README.md", "m = \"0.1.0\"\n"),
        (
            "m/release.toml",
            "version-lines = [{ file = \"../README.md\", line = '{package} = \"{version}\"' }]\n",
        ),
    ]);
    let m = vec![Moving {
        name: "m".into(),
        dir:  "m".into(),
    }];
    let moved = planned(d.path(), &m, &v("0.1.0"), &v("0.2.0")).unwrap();
    assert_eq!(moved.moved[0].file, "README.md");
    assert_eq!(moved.files, ["README.md"]);
}

#[test]
fn a_member_reads_its_own_release_toml_and_an_empty_array_moves_nothing() {
    // Mutation: reading the root's `release.toml` for a member moves the
    // member's readme though its own setting turns it off.
    let d = dir(&[("m/README.md", "m = \"0.1.0\"\n")]);
    let m = vec![Moving {
        name: "m".into(),
        dir:  "m".into(),
    }];
    let moved = planned(d.path(), &m, &v("0.1.0"), &v("0.2.0")).unwrap();
    assert_eq!(moved.moved[0].file, "m/README.md");
    std::fs::write(d.path().join("m/release.toml"), "version-lines = []\n").unwrap();
    assert_eq!(
        planned(d.path(), &m, &v("0.1.0"), &v("0.2.0")).unwrap(),
        Planned::default()
    );
}

#[test]
fn a_release_toml_that_does_not_read_refuses_for_both_of_its_keys() {
    // Mutation: an unreadable setting taken as unset moves the default, and
    // the own lines read it as declaring nothing, so the two readers disagree.
    let d = dir(&[("release.toml", "version-lines = [\"README.md\"]\n")]);
    match planned(d.path(), &x(), &v("0.1.0"), &v("0.1.1")) {
        Err(LinesError::Declaration(e)) => assert_eq!(e.file, "release.toml"),
        other => panic!("{other:?}"),
    }
    assert_eq!(
        lines::declaration(d.path(), ".").unwrap_err().file,
        "release.toml"
    );
    std::fs::write(
        d.path().join("release.toml"),
        "version-lines = [{ file = \"README.md\", line = \"{version} {version}\" }]\n",
    )
    .unwrap();
    assert!(matches!(
        planned(d.path(), &x(), &v("0.1.0"), &v("0.1.1")),
        Err(LinesError::Pattern { .. })
    ));
}

#[test]
fn a_file_that_cannot_be_read_is_named() {
    // Mutation: the bare io error says nothing of which file.
    let d = dir(&[("README.md/inner", "a directory where the file is\n")]);
    match planned(d.path(), &x(), &v("0.1.0"), &v("0.1.1")) {
        Err(LinesError::Io {
            file,
            ..
        }) => assert_eq!(file, "README.md"),
        other => panic!("{other:?}"),
    }
}

/// The `release.toml` at the root of a directory holding only `text` there.
fn declared(text: &str) -> Result<lines::Declaration, lines::Unread> {
    let d = dir(&[("release.toml", text)]);
    lines::declaration(d.path(), ".")
}

fn entry(file: &str, line: &str) -> Entry {
    Entry {
        file: file.into(),
        line: line.into(),
    }
}

#[test]
fn version_lines_reads_inline_and_as_tables_decoded_and_other_keys_are_left_alone() {
    // Mutation: the raw text of a string taken for its value keeps `\"`;
    // `[[version-lines]]` refused as no array; an unknown key refused.
    let want = [entry("README.md", "{package} = \"{version}\""), entry("a b.md", "v{version}")];
    let inline = declared(
        "other = 1\nversion-lines = [\n  { file = \"README.md\", line = \"{package} = \\\"{version}\\\"\", note = 2 },\n  { file = 'a b.md', line = 'v{version}' },\n]\n[tool]\nx = true\n",
    )
    .unwrap();
    assert_eq!(inline.version_lines.as_deref(), Some(&want[..]));
    assert_eq!(inline.shared_version, None);
    let tables = declared(
        "shared-version = false\n[[version-lines]]\nfile = \"README.md\"\nline = '{package} = \"{version}\"'\n[[version-lines]]\nfile = \"a b.md\"\nline = \"v{version}\"\nnote = 2\n",
    )
    .unwrap();
    assert_eq!(tables.version_lines.as_deref(), Some(&want[..]));
    assert!(tables.is_own());
    assert_eq!(
        declared("shared-version = \"g\"\n").unwrap().shared_version,
        Some(lines::SharedVersion::Group("g".into()))
    );
    assert_eq!(declared("").unwrap(), lines::Declaration::default());
}

#[test]
fn a_key_held_as_other_than_described_refuses_naming_the_file() {
    // Mutation: a key of the wrong shape read as unset, so the default moves
    // or the member reads as shared.
    for text in [
        "shared-version = 1\n",
        "shared-version = [false]\n",
        "version-lines = \"README.md\"\n",
        "version-lines = [1]\n",
        "version-lines = [[\"README.md\"]]\n",
        "version-lines = [{ file = \"README.md\" }]\n",
        "version-lines = [{ line = \"{version}\" }]\n",
        "version-lines = [{ file = 1, line = \"{version}\" }]\n",
        "[version-lines]\nfile = \"README.md\"\nline = \"{version}\"\n",
        "version-lines = [\n",
        "a = 1\na = 2\n",
    ] {
        match declared(text) {
            Err(e) => assert_eq!(e.file, "release.toml", "{text}"),
            Ok(d) => panic!("{text:?} read as {d:?}"),
        }
    }
}

#[test]
fn the_bump_writes_the_workspace_version_only_where_the_root_carries_one() {
    // Mutation: the workspace table alone, or a member's manifest, taken for
    // the version the bump writes.
    let writes = |text: &str| {
        let d = dir(&[("Cargo.toml", text)]);
        version::cargo_writes_workspace(d.path())
    };
    assert!(writes("[workspace.package]\nversion = \"0.1.0\"\n").unwrap());
    assert!(writes("workspace = { package = { version = \"0.1.0\" } }\n").unwrap());
    assert!(!writes("[package]\nname = \"x\"\nversion = \"0.1.0\"\n").unwrap());
    assert!(
        !writes("[workspace]\nmembers = []\n[workspace.package]\nedition = \"2021\"\n").unwrap()
    );
    assert!(matches!(
        writes("[package\n"),
        Err(version::VersionError::Manifest(f, _)) if f == "Cargo.toml"
    ));
}
