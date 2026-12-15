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

use support::seats::{put, run_git, text};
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

// Mutation: a start that reads no row file misses the class the row file gives, which fails the
// first assertion. A start that does not list the directories still makes every file here, since
// the bind gives the seat another set of files and that alone makes a full run; the row file added
// alone is held by the test of it after this one. A start that names no file put by hand fails the
// second assertion, and one that skips by the record where the engine's entry differs leaves the
// file changed by hand and fails the assertion that it is written back.
#[test]
fn a_row_file_given_with_its_dispatch_a_file_put_by_hand_and_a_record_of_another_build_are_found() {
    let d = started();
    // A row file of its own gives a class that names the template no class named.
    put(
        d.path(),
        "registry/more.toml",
        "[[seat_class]]\nid = \"sparing\"\ndescription = \"d\"\nagent = \"spare\"\n",
    );
    // A file is given to the seat that dispatches its class, and the seat is bound at a start that
    // binds, so the class the row file gives is dispatched by the class row of the fixture, whose
    // file changes with it.
    let classes = d.path().join("registry/classes.toml");
    let rows = std::fs::read_to_string(&classes).unwrap();
    std::fs::write(
        &classes,
        rows.replace(
            "[\"voicing\", \"checking\"]",
            "[\"voicing\", \"checking\", \"sparing\"]",
        ),
    )
    .unwrap();
    run_git(d.path(), &["add", "registry"]);
    run_git(d.path(), &[
        "commit",
        "-qm",
        "a row file and the dispatch of its class",
    ]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert!(
        d.path().join(".claude/agents/spare.md").is_file(),
        "the row file given with its dispatch gives its file"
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

// Mutation: a generation record that holds no listing of the registry's directory, or a start that
// keeps the binding and compares no listing, leaves the row file added alone unread, which fails
// the first assertion; a start that gives the bound seat the file of every class a row file
// declares, not only of the classes its own rows list, writes the row file's file and fails the
// second.
#[test]
fn a_row_file_added_alone_is_read_at_a_start_that_keeps_the_binding_and_gives_no_file() {
    let d = started();
    let record = d.path().join(".git/homma/generated.toml");
    let was: toml::Value = toml::from_str(&std::fs::read_to_string(&record).unwrap()).unwrap();
    assert!(
        was["read"].get("registry/more.toml").is_none(),
        "the row file is not there before: {was:?}"
    );
    put(
        d.path(),
        "registry/more.toml",
        "[[seat_class]]\nid = \"sparing\"\ndescription = \"d\"\nagent = \"spare\"\n",
    );
    let out = at(d.path(), "resume");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let kept: toml::Value = toml::from_str(&std::fs::read_to_string(&record).unwrap()).unwrap();
    assert!(
        kept["read"].get("registry/more.toml").is_some(),
        "the row file added alone is read and kept in the record: {kept:?}"
    );
    assert!(
        !d.path().join(".claude/agents/spare.md").exists(),
        "the class it gives is dispatched by no row of the bound seat, so no file is written"
    );
}

/// A time long before any record a test makes, which a file is given so that the record's own write
/// is later than the file's.
const LONG_AGO: u64 = 1_000_000_000;

/// The modification time of `path` set to `secs` after the epoch, and nothing else of it.
fn set_time(path: &Path, secs: u64) {
    let file = std::fs::OpenOptions::new().write(true).open(path).unwrap();
    file.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs))
        .unwrap();
}

/// A file as the generation record sees it: its inode, its size and its modification time.
fn as_recorded(path: &Path) -> (u64, u64, i64, i64) {
    let meta = std::fs::metadata(path).unwrap();
    (meta.ino(), meta.len(), meta.mtime(), meta.mtime_nsec())
}

/// `from` in the file at `path` replaced by `to` of the same length, written into the same inode, and
/// the file given back its modification time: it is as the record saw it in size, time and inode
/// and holds other bytes.
fn changed_unseen(path: &Path, from: &str, to: &str) {
    assert_eq!(from.len(), to.len(), "the change keeps the size");
    let seen = as_recorded(path);
    let was = std::fs::read_to_string(path).unwrap();
    assert!(was.contains(from), "{} holds {from}", path.display());
    let mut file = std::fs::OpenOptions::new().write(true).open(path).unwrap();
    std::io::Write::write_all(&mut file, was.replace(from, to).as_bytes()).unwrap();
    drop(file);
    set_time(path, u64::try_from(seen.2).unwrap());
    assert_eq!(
        as_recorded(path),
        seen,
        "the file looks as the record saw it"
    );
}

// Mutation: a start that opens and renders the templates whatever the record says writes the
// changed bytes into the agent file, which fails the first assertion; one that takes no note of a
// template whose time moved misses the change at the third start, which fails the second.
#[test]
fn a_second_start_opens_no_template_whose_entry_is_as_recorded() {
    let d = with_own(&[step("a", &["true"], "")]);
    with_agent_classes(d.path());
    let template = d.path().join(".shared/agents/coordinating.md.tmpl");
    set_time(&template, LONG_AGO);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let agent = d.path().join(".claude/agents/coordinating.md");
    let first = std::fs::read(&agent).unwrap();
    changed_unseen(&template, "Body of", "Dody of");
    assert_eq!(at(d.path(), "resume").status.code(), Some(0));
    assert_eq!(
        std::fs::read(&agent).unwrap(),
        first,
        "a template that looks as recorded is not opened"
    );
    // The control: the same change seen by its time is found and written.
    set_time(&template, LONG_AGO + 1);
    assert_eq!(at(d.path(), "resume").status.code(), Some(0));
    assert!(
        String::from_utf8(std::fs::read(&agent).unwrap())
            .unwrap()
            .contains("Dody of"),
        "a template whose time moved is read"
    );
}

// Mutation: a start that reads every row file whatever the record says gives the class its new
// template, which writes `bbbbb.md` and takes `aaaaa.md` away and fails the first two assertions; one
// that takes no note of a row file whose time moved fails the last.
#[test]
fn a_second_start_opens_no_row_file_whose_entry_is_as_recorded() {
    let d = with_own(&[step("a", &["true"], "")]);
    with_agent_classes(d.path());
    for name in ["aaaaa", "bbbbb"] {
        put(
            d.path(),
            &format!(".shared/agents/{name}.md.tmpl"),
            &format!("---\nname: {name}\ndescription: d\n---\n\nBody of {{{{ name }}}}.\n"),
        );
    }
    put(
        d.path(),
        "registry/more.toml",
        "[[seat_class]]\nid = \"sparing\"\ndescription = \"d\"\nagent = \"aaaaa\"\n",
    );
    // The seat that the start binds dispatches the class, so it is given the file.
    let classes = d.path().join("registry/classes.toml");
    let rows = std::fs::read_to_string(&classes).unwrap();
    std::fs::write(
        &classes,
        rows.replace(
            "[\"voicing\", \"checking\"]",
            "[\"voicing\", \"checking\", \"sparing\"]",
        ),
    )
    .unwrap();
    run_git(d.path(), &["add", ".shared", "registry"]);
    run_git(d.path(), &[
        "commit",
        "-qm",
        "a class and two more templates",
    ]);
    let rows = d.path().join("registry/more.toml");
    set_time(&rows, LONG_AGO);
    let first = at(d.path(), "startup");
    assert_eq!(first.status.code(), Some(0), "{}", said(&first));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let (old, new) = (
        d.path().join(".claude/agents/aaaaa.md"),
        d.path().join(".claude/agents/bbbbb.md"),
    );
    assert!(old.is_file() && !new.exists());
    changed_unseen(&rows, "\"aaaaa\"", "\"bbbbb\"");
    assert_eq!(at(d.path(), "resume").status.code(), Some(0));
    assert!(
        old.is_file(),
        "a row file that looks as recorded is not read"
    );
    assert!(!new.exists(), "and gives nothing new");
    // The control: the same change seen by its time is found.
    set_time(&rows, LONG_AGO + 1);
    assert_eq!(at(d.path(), "resume").status.code(), Some(0));
    assert!(
        new.is_file() && !old.exists(),
        "a row file whose time moved is read"
    );
}

// Mutation: a generation record that holds no listing of the directory a layer lies in, or a start
// that reads no layer, leaves the layer put alone unfound, which fails the second assertion.
#[test]
fn a_layer_of_the_manifest_added_alone_is_found_by_the_next_start() {
    let d = with_own(&[step("a", &["true"], "")]);
    with_agent_classes(d.path());
    let manifest = std::fs::read_to_string(d.path().join("homma.toml")).unwrap();
    put(
        d.path(),
        "homma.toml",
        &format!("layers = [\"homma.team.toml\"]\n{manifest}"),
    );
    run_git(d.path(), &["commit", "-qam", "a layer named"]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let record = d.path().join(".git/homma/generated.toml");
    assert!(
        !std::fs::read_to_string(&record)
            .unwrap()
            .contains("homma.team.toml"),
        "a layer that is not there is not read"
    );
    put(d.path(), "homma.team.toml", "");
    assert_eq!(at(d.path(), "resume").status.code(), Some(0));
    assert!(
        std::fs::read_to_string(&record)
            .unwrap()
            .contains("homma.team.toml"),
        "the layer put alone is found and read"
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
