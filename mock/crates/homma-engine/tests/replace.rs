//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma replace` by the built engine, over a planted repository.

#![cfg(unix)]

mod support;

use std::collections::BTreeMap;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};

use support::{bin, clone_at, git_in, minimal_config_toml};

/// A repository holding `files`, all staged: the directory to keep, and its root.
fn holding(files: &[(&str, &str)]) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    clone_at(dir.path(), "ws", None);
    let root = dir.path().join("ws");
    for (path, text) in files {
        write(&root, path, text);
    }
    git_in(&root, &["add", "."]);
    (dir, root)
}

fn write(root: &Path, path: &str, text: &str) {
    let file = root.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

fn read(root: &Path, path: &str) -> String {
    std::fs::read_to_string(root.join(path)).unwrap()
}

/// The bytes of every file under `root` but the git directory's, a link not followed.
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut all = BTreeMap::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            let kind = entry.file_type().unwrap();
            if kind.is_dir() && !path.ends_with(".git") {
                dirs.push(path);
            } else if kind.is_file() {
                all.insert(path.clone(), std::fs::read(path).unwrap());
            }
        }
    }
    all
}

/// A run's exit, and what it printed on each stream.
type Ran = (Option<i32>, String, String);

fn ran(out: std::process::Output) -> Ran {
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// What `homma replace` with `args` gave, called in `here`.
fn replace(here: &Path, args: &[&str]) -> Ran {
    ran(bin()
        .current_dir(here)
        .arg("replace")
        .args(args)
        .output()
        .unwrap())
}

/// What `line` gave, typed in `here` into a shell that finds the engine as `homma`.
fn typed(here: &Path, line: &str) -> Ran {
    let bin_dir = tempfile::tempdir().unwrap();
    symlink(
        assert_cmd::cargo::cargo_bin("homma-engine"),
        bin_dir.path().join("homma"),
    )
    .unwrap();
    let path = std::env::join_paths(
        std::iter::once(bin_dir.path().to_path_buf())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    ran(std::process::Command::new("bash")
        .args(["--noprofile", "--norc", "-c", line])
        .current_dir(here)
        .env("PATH", path)
        .output()
        .unwrap())
}

/// What the first call prints, and the line that writes what it shows.
fn shown(here: &Path, args: &[&str]) -> (String, String) {
    let before = files(here);
    let (code, out, err) = replace(here, args);
    assert_eq!((code, err.as_str()), (Some(0), ""), "{out}");
    assert_eq!(files(here), before, "a first call writes nothing");
    let (text, line) = out.split_once("write them: ").unwrap();
    (text.to_string(), line.to_string())
}

const THREE: &[(&str, &str)] = &[
    ("a.rs", "let old = 1;\nold + old\n"),
    ("sub/b.rs", "// older\n\nfn f() { old() }"),
    ("sub/c.rs", "nothing\n"),
];

// Mutation that fails it: the files written by the first call; a choice that is not the line; or a
// byte changed that is no place.
#[test]
fn a_replace_shows_first_and_its_choice_writes_every_place() {
    let (_dir, root) = holding(THREE);
    let mut after = files(&root);
    let (text, line) = shown(&root, &["--from", "old", "--to", "new", "."]);
    assert_eq!(
        text,
        "5 places in 2 files, nothing written\na.rs:1 (3): let old = 1;\nsub/b.rs:1 (2): // older\n"
    );
    let mark = line
        .strip_prefix("homma replace --from=old --to=new --write=")
        .and_then(|rest| rest.strip_suffix(" .\n"))
        .unwrap_or_else(|| panic!("{line}"));
    assert_eq!(mark.len(), 8);
    let (code, out, err) = typed(&root, &line);
    assert_eq!((code, err.as_str()), (Some(0), ""));
    assert_eq!(out, "replaced 5 places in 2 files\na.rs\nsub/b.rs\n");
    after.insert(root.join("a.rs"), b"let new = 1;\nnew + new\n".to_vec());
    after.insert(
        root.join("sub/b.rs"),
        b"// newer\n\nfn f() { new() }".to_vec(),
    );
    assert_eq!(files(&root), after);
}

// Mutation that fails it: a count in the place of the mark, which is the same after the write where
// what the text becomes holds it.
#[test]
fn a_line_typed_twice_writes_once_and_a_mark_of_other_places_writes_nothing() {
    let (_dir, root) = holding(&[("a", "foo a foo\n"), ("b", "foo\n")]);
    let (_, line) = shown(&root, &["--from", "foo", "--to", "foobar", "."]);
    assert_eq!(typed(&root, &line).0, Some(0));
    let once = files(&root);
    assert_eq!(read(&root, "a"), "foobar a foobar\n");
    let (code, out, err) = typed(&root, &line);
    assert_eq!((code, out.as_str()), (Some(1), ""));
    assert!(
        err.contains("is not the mark of what is there now, 3 places in 2 files"),
        "{err}"
    );
    assert_eq!(files(&root), once);
    // as many places, and not the ones that were shown
    let (_, line) = shown(&root, &["--from", "foobar", "--to", "x", "."]);
    write(&root, "b", "none\n");
    write(&root, "c", "foobar\n");
    let before = files(&root);
    assert_eq!(typed(&root, &line).0, Some(1));
    assert_eq!(files(&root), before);
}

// Mutation that fails it: the text read as a pattern, or cut at its newline; places found
// overlapping, which the edit refuses.
#[test]
fn a_text_is_looked_for_as_it_is_and_left_to_right() {
    let from = "it's $x.y(\n\t*";
    let (_dir, root) = holding(&[
        ("held", "a it's $x.y(\n\t* b"),
        ("near", "a it's $x-y(\n\t* b"),
        ("runs", "aaaaa"),
    ]);
    let (_, line) = shown(&root, &["--from", from, "--to=-$1", "."]);
    let (code, _, err) = typed(&root, &line);
    assert_eq!((code, err.as_str()), (Some(0), ""));
    assert_eq!(read(&root, "held"), "a -$1 b");
    assert_eq!(read(&root, "near"), "a it's $x-y(\n\t* b");
    // taken out where what it becomes is empty
    let (_, line) = shown(&root, &["--from= $x-y(\n\t*", "--to=", "near"]);
    assert_eq!(typed(&root, &line).0, Some(0));
    assert_eq!(read(&root, "near"), "a it's b");
    let (text, line) = shown(&root, &["--from", "aa", "--to", "b", "runs"]);
    assert!(text.starts_with("2 places in 1 file,"), "{text}");
    assert_eq!(typed(&root, &line).0, Some(0));
    assert_eq!(read(&root, "runs"), "bba");
}

// Mutation that fails it: a line that can name nothing answered with exit 0.
#[test]
fn a_line_that_finds_nothing_or_says_nothing_writes_nothing() {
    let (_dir, root) = holding(THREE);
    let before = files(&root);
    let nowhere = "homma: the text is in no file there";
    for (args, code, starts) in [
        (&["--from", "absent", "--to", "x", "."][..], 1, nowhere),
        (
            &["--from", "absent", "--to", "x", "--write", "00000000", "."],
            1,
            nowhere,
        ),
        (
            &["--from", "old", "--to", "new", "a.rs", "sbu"],
            1,
            "homma: git lists no file under `sbu`",
        ),
        (&["--from", "", "--to", "new", "."], 2, "homma: "),
        (
            &["--from", "old", "--to", "old", "."],
            2,
            "homma: `--from` and `--to` are the same",
        ),
        (&["--from", "old", "--to", "new"], 2, "homma: "),
        (&["--from", "old", "."], 2, "homma: "),
        (
            &["--from", "old", "--to", "new", "--write", "5", "."],
            2,
            "homma: ",
        ),
    ] {
        let (got, out, err) = replace(&root, args);
        assert_eq!((got, out.as_str()), (Some(code), ""), "{args:?}: {err}");
        assert!(err.starts_with(starts), "{args:?}: {err}");
    }
    assert_eq!(files(&root), before);
    let outside = tempfile::tempdir().unwrap();
    let (code, _, err) = replace(outside.path(), &["--from", "a", "--to", "b", "."]);
    assert_eq!(code, Some(2));
    assert!(err.contains("is in no git work tree"), "{err}");
}

// Mutation that fails it: the files walked and not asked of git; a link followed, or one above the
// file not looked for; or bytes that are not text cut and joined.
#[test]
fn an_ignored_file_a_link_and_a_file_that_is_not_text_are_as_they_were() {
    let (dir, root) = holding(&[
        (".gitignore", "build\n"),
        ("run", "old\n"),
        ("gone", "old\n"),
        ("d/x", "old\n"),
        ("[x]", "old\n"),
        ("x", "old\n"),
    ]);
    write(&root, "build/out", "old\n");
    write(&root, "new", "old\n");
    std::fs::remove_file(root.join("gone")).unwrap();
    let outside = dir.path().join("outside");
    write(&outside, "x", "old\n");
    symlink(outside.join("x"), root.join("link")).unwrap();
    // git goes on listing `d/x`, which is outside now
    std::fs::remove_dir_all(root.join("d")).unwrap();
    symlink(&outside, root.join("d")).unwrap();
    std::fs::write(root.join("image"), b"\0old").unwrap();
    std::fs::write(root.join("latin"), b"\xe4 old").unwrap();
    std::fs::set_permissions(root.join("run"), std::fs::Permissions::from_mode(0o755)).unwrap();
    let (_, line) = shown(&root, &["--from", "old", "--to", "new", "."]);
    let (code, out, err) = typed(&root, &line);
    assert_eq!((code, err.as_str()), (Some(0), ""));
    assert_eq!(
        out,
        "replaced 4 places in 4 files; 2 files passed over for not being text; 1 tracked file not \
         on the disk\n[x]\nnew\nrun\nx\n"
    );
    assert_eq!(read(&outside, "x"), "old\n");
    assert!(root.join("link").is_symlink());
    assert_eq!(read(&root, "build/out"), "old\n");
    assert_eq!(std::fs::read(root.join("image")).unwrap(), b"\0old");
    assert_eq!(std::fs::read(root.join("latin")).unwrap(), b"\xe4 old");
    let mode = std::fs::metadata(root.join("run"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o755, "an executable file stays one");
    // a path means itself
    let (text, _) = shown(&root, &["--from", "new", "--to", "old", "[x]"]);
    assert!(text.starts_with("1 place in 1 file,"), "{text}");
}

// Mutation that fails it: the record written with the rest, or the rest written round it.
#[test]
fn a_place_in_a_file_one_verb_writes_refuses_the_whole() {
    let manifest = format!(
        "{}\n[replace.written_by]\n\":(glob)**/.synced\" = \"keep sync\"\n",
        minimal_config_toml()
    );
    let (_dir, root) = holding(&[
        ("homma.toml", &manifest),
        ("a", "old\n"),
        ("deep/.synced", "old\n"),
        (".homma/milestones.toml", "# old\n"),
    ]);
    let before = files(&root);
    let run = |paths: &[&str]| {
        let mut args = vec!["--from", "old", "--to", "new"];
        args.extend_from_slice(paths);
        replace(&root, &args)
    };
    let (code, out, err) = run(&["a", "deep"]);
    assert_eq!((code, out.as_str()), (Some(1), ""));
    assert_eq!(
        err,
        "homma: `deep/.synced` is written by `keep sync` alone, and nothing was written\n"
    );
    let (code, _, err) = run(&["a", ".homma"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("`homma milestone`"), "{err}");
    assert_eq!(files(&root), before);
    // with no place in it, it stops nothing
    write(&root, "deep/.synced", "other\n");
    let (code, out, err) = run(&["a", "deep"]);
    assert_eq!((code, err.as_str()), (Some(0), ""));
    assert!(out.starts_with("1 place in 1 file,"), "{out}");
}

// Mutation that fails it: a file of a name the edit does not take offered with a line that can never
// write it, or passed over with the text left in it.
#[test]
fn a_file_whose_name_the_edit_does_not_take_is_named_at_the_first_call() {
    let (_dir, root) = holding(&[("a", "old\n"), ("two\nlines", "old\n")]);
    let before = files(&root);
    let (code, out, err) = replace(&root, &["--from", "old", "--to", "new", "."]);
    assert_eq!((code, out.as_str()), (Some(1), ""));
    assert!(
        err.contains("lines") && err.contains("nothing was written"),
        "{err}"
    );
    assert_eq!(files(&root), before);
}

// Mutation that fails it: a line printed whole, or cut at its start with its place left out.
#[test]
fn a_place_far_into_a_long_line_is_shown_with_what_is_round_it() {
    let long = format!("first\n{}<old>{}\n", "ä".repeat(900), "b".repeat(900));
    let (_dir, root) = holding(&[("min.js", &long)]);
    let (text, _) = shown(&root, &["--from", "old", "--to", "new", "."]);
    let line = text
        .lines()
        .nth(1)
        .and_then(|line| line.strip_prefix("min.js:2 (1): "))
        .unwrap_or_else(|| panic!("{text}"));
    assert_eq!(line.chars().count(), 160);
    assert!(line.contains("ä<old>b"), "{line}");
}

#[test]
fn a_replace_under_json_is_one_document_and_its_paths_are_from_the_call_s_directory() {
    let (_dir, root) = holding(THREE);
    let run = |args: &[&str]| {
        let out = bin()
            .current_dir(root.join("sub"))
            .args(["--output", "json", "replace", "--from", "old", "--to", "new"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()
    };
    let first = run(&[".."]);
    let mark = first["mark"].as_str().unwrap().to_string();
    let document = |written: bool| {
        serde_json::json!({
            "places": 5, "written": written, "mark": mark, "not_text": 0, "not_there": 0,
            "files": [
                { "path": "../a.rs", "places": 3, "line": 1 },
                { "path": "b.rs", "places": 2, "line": 1 },
            ],
        })
    };
    assert_eq!(first, document(false));
    assert_eq!(run(&["--write", &mark, ".."]), document(true));
    assert_eq!(read(&root, "a.rs"), "let new = 1;\nnew + new\n");
}
