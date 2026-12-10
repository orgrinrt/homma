//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A second start over the same inputs, over every file part 3 writes: it asks git once, renames
//! and creates nothing and changes neither the write record nor the generation record, while each
//! kind of change a start can meet is found and what it gives written.

mod support;

use std::collections::BTreeMap;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use support::seats::{put, text};
use support::start::{at, run, said, with_agent_classes};
use support::steps::{step, wait, with_own};

/// What a file is as a rename or a write would change it: its inode, its modification time to the
/// nanosecond and its bytes.
type Seen = (u64, i64, i64, Vec<u8>);

/// The files under `dir`, each by its path under `root`, as they are.
fn seen(root: &Path, dir: &Path, into: &mut BTreeMap<PathBuf, Seen>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            seen(root, &path, into);
        } else if let Ok(meta) = std::fs::metadata(&path) {
            into.insert(
                path.strip_prefix(root).unwrap().to_path_buf(),
                (
                    meta.ino(),
                    meta.mtime(),
                    meta.mtime_nsec(),
                    std::fs::read(&path).unwrap(),
                ),
            );
        }
    }
}

/// Every file part 3 writes or keeps a record in: the clone's `.claude`, the generation record and
/// the write record of the tree's local settings, which lie under the git directory's `homma`. The
/// records of the start itself and of the binding are left out, since a start writes those.
fn part_3_files(root: &Path) -> BTreeMap<PathBuf, Seen> {
    let mut all = BTreeMap::new();
    seen(root, &root.join(".claude"), &mut all);
    seen(root, &root.join(".git/homma"), &mut all);
    all.retain(|path, _| {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        !(name.starts_with("start.toml") || name.starts_with("seat.toml") || name == "start-filed")
    });
    all
}

/// The fixture, its first start made and its steps waited for.
fn started() -> tempfile::TempDir {
    let d = with_own(&[step("a", &["true"], "")]);
    with_agent_classes(d.path());
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    d
}

/// A `git` ahead of the real one on the path of a child, which says each call it is given in
/// `log` and runs the real one: the directory to put on the path and the log's file.
fn shim(root: &Path) -> (PathBuf, PathBuf) {
    let real = std::process::Command::new("sh")
        .args(["-c", "command -v git"])
        .output()
        .unwrap();
    let real = String::from_utf8(real.stdout).unwrap().trim().to_string();
    let dir = root.join(".git/shim-dir");
    let log = root.join(".git/shim-log");
    std::fs::create_dir_all(&dir).unwrap();
    put(
        &dir,
        "git",
        &format!(
            "#!/bin/sh\necho \"$@\" >> '{}'\nexec '{real}' \"$@\"\n",
            log.display()
        ),
    );
    std::fs::set_permissions(dir.join("git"), std::fs::Permissions::from_mode(0o755)).unwrap();
    (dir, log)
}

/// A start of `resume`, which keeps the binding, with the shim's directory first on the path.
fn resumed_with(dir: &Path) -> std::process::Output {
    let path = format!(
        "{}:{}",
        dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    run(
        dir.parent().unwrap().parent().unwrap(),
        &[],
        "{\"source\":\"resume\"}",
        &[("PATH", &path)],
    )
}

// Mutation: a second start that writes a file again without a difference changes its inode or its
// time and fails the equality; one that asks git once per writer fails the count; one that rewrites
// either record fails the equality too.
#[test]
fn a_second_start_over_the_same_inputs_asks_git_once_and_changes_nothing_of_part_3() {
    let d = started();
    let (dir, log) = shim(d.path());
    let before = part_3_files(d.path());
    assert!(before.keys().any(|p| p.ends_with("agents/coordinating.md")));
    assert!(before.keys().any(|p| p.ends_with("homma/generated.toml")));
    let out = resumed_with(&dir);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(
        part_3_files(d.path()),
        before,
        "nothing of part 3 was touched"
    );
    let asked = std::fs::read_to_string(&log).unwrap();
    let runs = asked.lines().filter(|l| l.contains("check-ignore")).count();
    assert_eq!(runs, 1, "git is asked once: {asked}");
}

// Mutation: a start that reads no row file or does not list the directories misses the row file
// added alone, which fails the first assertion; one that skips by the record where the engine's
// entry differs fails the third.
#[test]
fn a_row_file_added_alone_a_file_put_by_hand_and_a_record_of_another_build_are_found() {
    let d = started();
    // A row file of its own gives a class that names the template no class named.
    put(
        d.path(),
        "registry/more.toml",
        "[[seat_class]]\nid = \"sparing\"\ndescription = \"d\"\nagent = \"spare\"\n",
    );
    assert_eq!(at(d.path(), "resume").status.code(), Some(0));
    assert!(
        d.path().join(".claude/agents/spare.md").is_file(),
        "the row file added alone gives its file"
    );
    // A file put into the agents directory by hand is named and left.
    put(d.path(), ".claude/agents/by-hand.md", "mine\n");
    let out = at(d.path(), "resume");
    assert!(text(&out).contains("by-hand.md"), "{}", said(&out));
    assert_eq!(
        std::fs::read_to_string(d.path().join(".claude/agents/by-hand.md")).unwrap(),
        "mine\n"
    );
    // A record another build wrote makes every file again, and a file whose bytes changed by hand
    // is written back.
    let record = d.path().join(".git/homma/generated.toml");
    let kept = std::fs::read_to_string(&record).unwrap();
    // The entry as this build wrote it, read from the record rather than from the build's own
    // environment, which would make the test rerun on every change of the package.
    let entry = kept
        .lines()
        .find(|l| l.starts_with("engine = "))
        .expect("the record holds the engine's revision")
        .to_string();
    let other = kept.replace(&entry, "engine = \"another build\"");
    assert_ne!(other, kept, "the record names the engine's revision");
    std::fs::write(&record, &other).unwrap();
    put(
        d.path(),
        ".claude/agents/coordinating.md",
        "changed by hand\n",
    );
    assert_eq!(at(d.path(), "resume").status.code(), Some(0));
    assert_ne!(
        std::fs::read_to_string(d.path().join(".claude/agents/coordinating.md")).unwrap(),
        "changed by hand\n",
        "a file changed by hand is written back"
    );
    assert!(
        std::fs::read_to_string(&record).unwrap().contains(&entry),
        "the record is written anew with this engine's entry"
    );
}

// Mutation: a start that prints the check's lines only where the tree has no generation record yet,
// as one that took the check's answer from the record of part 3 would, misses the change of the
// variable at the second start, which fails the second assertion.
#[test]
fn the_check_reads_the_environment_at_both_starts() {
    let d = started();
    let first = run(d.path(), &[], "{\"source\":\"resume\"}", &[(
        "FIXTURE_REGION",
        "north",
    )]);
    assert_eq!(first.status.code(), Some(0), "{}", said(&first));
    let second = run(d.path(), &[], "{\"source\":\"resume\"}", &[]);
    assert!(
        text(&second).contains("FIXTURE_REGION") && text(&second).contains("missing"),
        "the miss is reported at the second start: {}",
        said(&second)
    );
    assert!(
        !text(&first).contains("FIXTURE_REGION env_dialog missing"),
        "and not at the first: {}",
        said(&first)
    );
}
