//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A line the frame prints, typed where it was printed, reads the workspace of the call that printed
//! it, whichever way that call named it.
#![cfg(unix)]

mod support;

use std::path::{Path, PathBuf};

use support::{clone_at, minimal_config_toml};

/// The cap of the workspace a call reads, under which its answers are cut, and that of every other,
/// under which none is.
const READ: usize = 40;
const OTHER: usize = 100_000;

/// The words of `homma sample` that print a text over two caps of the workspace read, and one choice.
const ASKS: &str = "sample --lines 100 --choices 1";

/// A repository at `rel` under `dir` with a manifest that cuts at `cap` bytes.
fn workspace(dir: &Path, rel: &str, cap: usize) -> PathBuf {
    let root = dir.join(rel);
    let (above, name) = (root.parent().unwrap(), root.file_name().unwrap());
    std::fs::create_dir_all(above).unwrap();
    clone_at(above, name.to_str().unwrap(), None);
    let text = format!("{}\n[more]\ncap_bytes = {cap}\n", minimal_config_toml());
    std::fs::write(root.join("homma.toml"), text).unwrap();
    root
}

/// The engine as `engine`, and as `homma` behind a stand-in of the launcher, in a directory for the
/// search path. The stand-in hands the engine the directory of the nearest manifest at or above the
/// working directory, or `outside` where there is none.
fn programs(dir: &Path, outside: &Path) -> PathBuf {
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::os::unix::fs::symlink(
        assert_cmd::cargo::cargo_bin("homma-engine"),
        bin.join("engine"),
    )
    .unwrap();
    let launcher = format!(
        r#"#!/bin/sh
at=$(pwd -P)
while [ ! -f "$at/homma.toml" ] && [ "$at" != / ]; do
    at=$(dirname "$at")
done
[ -f "$at/homma.toml" ] || at='{}'
exec engine --dir "$at" "$@"
"#,
        outside.display()
    );
    homma_fixture::script(&bin.join("homma"), &launcher, 0o755);
    bin
}

/// What a shell gave for `line` in `cwd` with `bin` first on its path: its exit and both streams.
fn typed(bin: &Path, cwd: &Path, line: &str) -> (Option<i32>, String, String) {
    let path = std::env::join_paths(
        std::iter::once(bin.to_path_buf())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let out = std::process::Command::new("bash")
        .args(["--noprofile", "--norc", "-c", line])
        .current_dir(cwd)
        .env("PATH", path)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// The line that takes up the rest of the cut `err` says.
fn rest_of(err: &str) -> &str {
    err.trim_end()
        .split_once("; the rest: ")
        .unwrap_or_else(|| panic!("nothing is cut: {err:?}"))
        .1
}

/// Runs `call` in `cwd`, and holds the choice and the line of the cut it prints to carrying `flag`
/// after the verb, and to reading the workspace it read once they are typed there: the choice cut by
/// that one's cap, and the rest found in that one's store. The line of the cut is handed back.
fn read_back(bin: &Path, cwd: &Path, call: &str, flag: &str) -> String {
    let (code, out, err) = typed(bin, cwd, call);
    assert_eq!(code, Some(0), "{call}: {err}");
    let choice = out.lines().last().unwrap();
    assert_eq!(
        choice,
        format!("10 lines: homma sample{flag} --lines=10"),
        "{call}"
    );
    let more = format!("homma more{flag} ");
    let rest = rest_of(&err).to_string();
    assert!(rest.starts_with(&more), "{call}: {rest}");

    let line = choice.split_once(": ").unwrap().1;
    let (code, out, err) = typed(bin, cwd, line);
    assert_eq!(code, Some(0), "{call}: {line}: {err}");
    assert!(out.starts_with("line 1 of 10\n"), "{call}: {line}: {out}");
    // The cap of the workspace read cuts it, and no other's does.
    rest_of(&err);

    let (code, out, err) = typed(bin, cwd, &rest);
    assert_eq!(code, Some(0), "{call}: {rest}: {err}");
    assert!(out.contains(" of 100\n"), "{call}: {rest}: {out}");
    // What is left of the rest is named the same way.
    assert!(rest_of(&err).starts_with(&more), "{call}: {err}");
    rest
}

// Mutation that fails it: the lines written without the manifest, with a relative one made absolute,
// or with one a shell reads as two words; or the flag put before the verb.
#[test]
fn a_line_names_the_manifest_its_caller_gave() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path().canonicalize().unwrap();
    let read = workspace(&dir, "read", READ);
    workspace(&dir, "of two words", READ);
    let other = workspace(&dir, "other", OTHER);
    let bin = programs(&dir, &other);
    let absolute = read.join("homma.toml").display().to_string();
    for (given, flag) in [
        (absolute.as_str(), format!(" --config={absolute}")),
        (
            "../read/homma.toml",
            " --config=../read/homma.toml".to_string(),
        ),
        (
            "'../of two words/homma.toml'",
            " '--config=../of two words/homma.toml'".to_string(),
        ),
    ] {
        read_back(
            &bin,
            &other,
            &format!("homma --config={given} {ASKS}"),
            &flag,
        );
        read_back(
            &bin,
            &other,
            &format!("homma {ASKS} --config {given}"),
            &flag,
        );
    }
}

// Mutation that fails it: a manifest given by name compared as a directory is, and left off the lines
// where the directory finds the same one, under which they read another manifest that lies beside it.
#[test]
fn a_line_names_the_manifest_its_caller_gave_inside_its_own_workspace() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path().canonicalize().unwrap();
    let here = workspace(&dir, "here", OTHER);
    let text = std::fs::read_to_string(here.join("homma.toml")).unwrap();
    let cuts = text.replace(&OTHER.to_string(), &READ.to_string());
    std::fs::write(here.join("named.toml"), cuts).unwrap();
    let own = workspace(&dir, "own", READ);
    let bin = programs(&dir, &dir.join("none"));
    for (cwd, given) in [(&here, "named.toml"), (&own, "homma.toml")] {
        let call = format!("homma --config={given} {ASKS}");
        read_back(&bin, cwd, &call, &format!(" --config={given}"));
    }
}

// Mutation that fails it: the directory the engine was given passed over, or looked for among all that
// lie above the working one and not compared with the nearest that holds a manifest.
#[test]
fn a_line_names_the_manifest_of_a_directory_the_working_one_does_not_find() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path().canonicalize().unwrap();
    let read = workspace(&dir, "read", READ);
    let other = workspace(&dir, "other", OTHER);
    let within = workspace(&dir, "read/within", OTHER);
    let nowhere = dir.join("nowhere");
    std::fs::create_dir_all(&nowhere).unwrap();
    let bin = programs(&dir, &read);
    let flag = format!(" --config={}", read.join("homma.toml").display());
    let given = format!("engine --dir '{}' {ASKS}", read.display());
    for cwd in [&other, &within, &nowhere] {
        read_back(&bin, cwd, &given, &flag);
    }
    // Outside every workspace the launcher hands on the one its person names, and a line printed
    // there is good from inside another one too.
    let rest = read_back(&bin, &nowhere, &format!("homma {ASKS}"), &flag);
    let (code, out, err) = typed(&bin, &other, &rest);
    assert_eq!(code, Some(0), "{err}");
    assert!(out.contains(" of 100\n"), "{out}");
}

// Mutation that fails it: the manifests compared as files, each link followed, under which a link makes
// two workspaces one.
#[test]
fn a_line_names_the_manifest_of_a_workspace_that_shares_it_by_a_link() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path().canonicalize().unwrap();
    let here = workspace(&dir, "here", READ);
    let read = workspace(&dir, "read", OTHER);
    std::fs::remove_file(read.join("homma.toml")).unwrap();
    std::os::unix::fs::symlink("../here/homma.toml", read.join("homma.toml")).unwrap();
    let bin = programs(&dir, &dir.join("none"));
    let flag = format!(" --config={}", read.join("homma.toml").display());
    let call = format!("engine --dir '{}' {ASKS}", read.display());
    read_back(&bin, &here, &call, &flag);
}

// Mutation that fails it: the flag written always, the working directory alone compared and not what
// lies above it, or two spellings of one directory taken for two.
#[test]
fn a_line_carries_no_path_where_its_directory_finds_the_workspace_itself() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path().canonicalize().unwrap();
    let read = workspace(&dir, "read", READ);
    let below = read.join("a/b");
    std::fs::create_dir_all(&below).unwrap();
    let link = dir.join("link");
    std::os::unix::fs::symlink(&read, &link).unwrap();
    let bin = programs(&dir, &dir.join("none"));
    let by_link = format!("engine --dir '{}' {ASKS}", link.display());
    for (cwd, call) in [
        (&read, format!("homma {ASKS}")),
        (&below, format!("homma {ASKS}")),
        (&link, format!("homma {ASKS}")),
        (&read, by_link.clone()),
        (&below, by_link),
        (&read, format!("engine --dir . {ASKS}")),
        (&read, format!("engine {ASKS}")),
    ] {
        read_back(&bin, cwd, &call, "");
    }
}

// Mutation that fails it: a manifest named that is not there, which every verb but a few refuses.
#[test]
fn a_directory_with_no_manifest_gives_a_line_nothing_to_name() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path().canonicalize().unwrap();
    let empty = dir.join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let cuts = workspace(&dir, "cuts", READ);
    let bin = programs(&dir, &dir.join("none"));
    let call = format!(
        "engine --dir '{}' sample --lines 1 --choices 1",
        empty.display()
    );
    for cwd in [&empty, &cuts] {
        let (code, out, err) = typed(&bin, cwd, &call);
        assert_eq!(
            (code, out.as_str(), err.as_str()),
            (
                Some(0),
                "line 1 of 1\n10 lines: homma sample --lines=10\n",
                ""
            )
        );
    }
    // Typed inside a workspace the choice reads that one, whose cap cuts it.
    let (code, _, err) = typed(&bin, &cuts, "homma sample --lines=10");
    assert_eq!(code, Some(0), "{err}");
    rest_of(&err);
}
