//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The generation of the agent files by class: written only where bytes differ, under the lock of
//! the directory, with the tree's generation record in its own git directory, and a file the
//! record holds that no class names any more taken away. Run as the binary over a tree committed
//! from the fixture under `tests/fixtures/seats/`; each run's report is read as JSON, whose
//! `made` names the files rendered and `written` the files whose bytes differed.

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

mod support;

use serde_json::Value;
use support::seats::{CLASSES, IGNORED, MANIFEST, put, run_git, text};

fn persona(name: &str, body: &str) -> String {
    format!("---\nname: {name}\ndescription: The {name} persona.\n---\n\n{body} {{{{ name }}}}.\n")
}

/// Wait out a tick of the file system's clock, so that what follows is newer than what came first.
fn tick() {
    std::thread::sleep(Duration::from_millis(40));
}

/// A git work tree with the fixture's rows, its two personas authored and one identity.
fn tree() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    run_git(d.path(), &["init", "-q"]);
    put(d.path(), ".gitignore", IGNORED);
    put(d.path(), "homma.toml", MANIFEST);
    put(d.path(), "registry/classes.toml", CLASSES);
    for n in ["coordinating", "reviewing"] {
        put(
            d.path(),
            &format!(".shared/agents/{n}.md.tmpl"),
            &persona(n, "Body of"),
        );
    }
    put(
        d.path(),
        ".shared/hands/pike/character.md",
        "---\nname: pike\nrole: the hand\n---\n\n# pike\n",
    );
    // The seat of the role `coordinator` is bound, and is given both files.
    support::seats::bind_as(d.path(), "coordinator");
    tick();
    d
}

/// `homma --output json agents render` over `root`, its report. The run fails where the report says that
/// none of the templates gave a file, and passes otherwise.
fn render(root: &Path) -> Value {
    let out = support::bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["--output", "json", "agents", "render"])
        .output()
        .unwrap();
    let report: Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {}", text(&out)));
    let ends = i32::from(report.get("none").is_some());
    assert_eq!(out.status.code(), Some(ends), "{}", text(&out));
    report
}

/// The names a field of a report lists, sorted.
fn names(report: &Value, field: &str) -> Vec<String> {
    let mut v: Vec<String> = report[field]
        .as_array()
        .unwrap_or_else(|| panic!("{field} in {report}"))
        .iter()
        .map(|n| n.as_str().unwrap().to_string())
        .collect();
    v.sort();
    v
}

fn agent(root: &Path, name: &str) -> PathBuf {
    root.join(format!(".claude/agents/{name}.md"))
}

fn record(root: &Path) -> PathBuf {
    root.join(".git/homma/generated.toml")
}

/// The inode and the modification time of each path, for the case that nothing was touched.
fn seen(paths: &[PathBuf]) -> Vec<(u64, i64, i64)> {
    paths
        .iter()
        .map(|p| {
            let m = fs::metadata(p).unwrap();
            (m.ino(), m.mtime(), m.mtime_nsec())
        })
        .collect()
}

#[test]
fn a_second_generation_writes_and_renames_nothing() {
    let d = tree();
    let first = render(d.path());
    // Mutation: a first run that records nothing leaves the second to make every file again.
    assert_eq!(names(&first, "made"), ["coordinating", "reviewing"]);
    assert_eq!(names(&first, "written"), ["coordinating", "reviewing"]);
    let paths = [agent(d.path(), "coordinating"), agent(d.path(), "reviewing"), record(d.path())];
    let before = seen(&paths);
    let second = render(d.path());
    // Mutation: a run that does not look the record up renders every file again, and one that
    // writes without comparing renames them.
    assert!(names(&second, "made").is_empty(), "{second}");
    assert!(names(&second, "written").is_empty(), "{second}");
    assert_eq!(seen(&paths), before);
    assert_eq!(names(&second, "agents"), ["coordinating", "reviewing"]);
}

#[test]
fn the_record_holds_each_entry_listing_digest_and_the_engine_s_revision() {
    let d = tree();
    render(d.path());
    let held: toml::Table = fs::read_to_string(record(d.path()))
        .unwrap()
        .parse()
        .unwrap();
    let version = support::bin().arg("--version").output().unwrap();
    let version = String::from_utf8(version.stdout).unwrap();
    // Mutation: a record without the engine's revision, as `homma --version` prints it.
    assert_eq!(
        format!("homma {}\n", held["engine"].as_str().unwrap()),
        version
    );
    let written = held["written"].as_table().unwrap();
    assert_eq!(written.len(), 2);
    for (name, entry) in written {
        let bytes = fs::read(agent(d.path(), name)).unwrap();
        // Mutation: a digest of anything but the file's bytes, or none.
        assert_eq!(
            entry["digest"].as_str().unwrap(),
            blake3::hash(&bytes).to_hex().as_str()
        );
        assert_eq!(
            entry["stat"]["size"].as_integer().unwrap() as usize,
            bytes.len()
        );
        assert!(entry["stat"]["inode"].as_integer().unwrap() > 0);
    }
    assert_eq!(held["templates"].as_table().unwrap().len(), 2);
    let listings = held["listings"].as_table().unwrap();
    // Mutation: a listing left out of the record is a change no run finds. The identities'
    // directory, the agent corpus and the agents directory are among them.
    for dir in [".shared/hands", ".shared/agents", ".claude/agents", "registry"] {
        assert!(listings.contains_key(dir), "{dir} in {listings:?}");
    }
    assert!(
        listings[".claude/agents"]
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n.as_str() == Some("reviewing.md")),
        "the agents directory's listing holds the files just written"
    );
    assert!(
        held["read"]
            .as_table()
            .unwrap()
            .contains_key("registry/classes.toml")
    );
}

/// A case of a hand change: what it is, the change made to the tree, and the files rendered again.
type HandChange<'a> = (&'a str, fn(&Path), &'a [&'a str]);

#[test]
fn a_hand_change_of_each_kind_is_found_and_the_file_made_again() {
    // Each case changes the tree alone, runs once, and names the files rendered. A file changed
    // or taken out is made again alone; what every file rests on moving makes every file again.
    let cases: [HandChange<'_>; 7] = [
        (
            "a template changed",
            |d| {
                put(
                    d,
                    ".shared/agents/reviewing.md.tmpl",
                    &persona("reviewing", "Changed"),
                );
            },
            &["reviewing"],
        ),
        (
            "an agent file changed",
            |d| {
                fs::write(agent(d, "coordinating"), "by hand\n").unwrap();
            },
            &["coordinating"],
        ),
        (
            "an agent file taken out",
            |d| {
                fs::remove_file(agent(d, "coordinating")).unwrap();
            },
            &["coordinating", "reviewing"],
        ),
        (
            "a row file changed",
            |d| {
                let rows = fs::read_to_string(d.join("registry/classes.toml")).unwrap();
                put(
                    d,
                    "registry/classes.toml",
                    &rows.replace("Reads a diff.", "Reads a diff well."),
                );
            },
            &["coordinating", "reviewing"],
        ),
        (
            "the manifest changed",
            |d| {
                let manifest = fs::read_to_string(d.join("homma.toml")).unwrap();
                put(d, "homma.toml", &format!("{manifest}\n# a note\n"));
            },
            &["coordinating", "reviewing"],
        ),
        (
            "a file put by hand into the agents directory",
            |d| {
                fs::write(agent(d, "stray"), "by hand\n").unwrap();
            },
            &["coordinating", "reviewing"],
        ),
        (
            "an identity added",
            |d| {
                put(
                    d,
                    ".shared/hands/second/character.md",
                    "---\nname: second\nrole: the other\n---\n\n# second\n",
                );
            },
            &["coordinating", "reviewing"],
        ),
    ];
    for (case, change, made) in cases {
        let d = tree();
        render(d.path());
        tick();
        change(d.path());
        let report = render(d.path());
        // Mutation: a kind of change the record does not rest on leaves `made` empty, and one it
        // rests on too widely renders the files it did not touch.
        assert_eq!(names(&report, "made"), made, "{case}: {report}");
        // Every file is as the classes give it afterwards, and a run after it makes nothing.
        let after = render(d.path());
        assert!(names(&after, "made").is_empty(), "{case}: {after}");
    }
}

#[test]
fn each_addition_alone_is_found_by_a_listing() {
    // A row file, a template, a layer's directory's entry, an identity and a file put by hand,
    // each added alone to a directory the record lists.
    let adds: [(&str, &str, &str); 4] = [
        ("a row file", "registry/extra.toml", ""),
        (
            "a template",
            ".shared/agents/loose.md.tmpl",
            "---\nname: loose\ndescription: Loose.\n---\n\nx\n",
        ),
        (
            "an identity",
            ".shared/hands/third/character.md",
            "---\nname: third\nrole: x\n---\n\n# third\n",
        ),
        ("a file by hand", ".claude/agents/by-hand.md", "mine\n"),
    ];
    for (case, path, body) in adds {
        let d = tree();
        render(d.path());
        tick();
        put(d.path(), path, body);
        let report = render(d.path());
        // Mutation: a listing the record does not hold leaves the addition unseen.
        assert_eq!(
            names(&report, "made"),
            ["coordinating", "reviewing"],
            "{case}: {report}"
        );
    }
}

#[test]
fn a_record_of_another_engine_revision_makes_every_file_again_and_is_written_anew() {
    let d = tree();
    render(d.path());
    let held = fs::read_to_string(record(d.path())).unwrap();
    let engine = held
        .lines()
        .find(|l| l.starts_with("engine"))
        .unwrap()
        .to_string();
    fs::write(
        record(d.path()),
        held.replace(&engine, "engine = \"another-build\""),
    )
    .unwrap();
    let report = render(d.path());
    // Mutation: a record whose engine entry is not compared leaves every file as it was.
    assert_eq!(
        names(&report, "made"),
        ["coordinating", "reviewing"],
        "{report}"
    );
    assert!(
        names(&report, "written").is_empty(),
        "equal bytes are not written: {report}"
    );
    assert!(
        !fs::read_to_string(record(d.path()))
            .unwrap()
            .contains("another-build")
    );
}

/// Change the bytes of the agent file `name` in place, to others of the same length, and give the
/// file the modification time it had, and the record `at`: a change within the tick of the
/// record's write.
fn changed_within_the_tick(d: &Path, name: &str, record_is_newer: bool) {
    let path = agent(d, name);
    let meta = fs::metadata(&path).unwrap();
    let held = meta.modified().unwrap();
    let mut bytes = fs::read(&path).unwrap();
    bytes[0] = b'#';
    {
        use std::io::Write as _;
        let mut file = fs::OpenOptions::new().write(true).open(&path).unwrap();
        file.write_all(&bytes).unwrap();
        file.set_modified(held).unwrap();
    }
    let recorded = if record_is_newer { held + Duration::from_secs(10) } else { held };
    fs::OpenOptions::new()
        .write(true)
        .open(record(d))
        .unwrap()
        .set_modified(recorded)
        .unwrap();
}

#[test]
fn a_file_changed_within_the_tick_of_the_record_s_write_is_checked() {
    let d = tree();
    render(d.path());
    changed_within_the_tick(d.path(), "coordinating", false);
    let report = render(d.path());
    // Mutation: a file whose time is not older than the record's own write taken as unchanged
    // because its size, time and inode are as recorded.
    assert_eq!(names(&report, "written"), ["coordinating"], "{report}");
    assert!(
        fs::read_to_string(agent(d.path(), "coordinating"))
            .unwrap()
            .starts_with("---"),
        "written back"
    );
}

#[test]
fn a_change_older_than_the_record_that_keeps_size_time_and_inode_is_not_seen() {
    // The control of the case above: with the record's write later than the file's time, the
    // entries are the whole of what the record knows, as git's index knows no more.
    let d = tree();
    render(d.path());
    changed_within_the_tick(d.path(), "coordinating", true);
    let report = render(d.path());
    assert!(names(&report, "made").is_empty(), "{report}");
    assert!(
        fs::read_to_string(agent(d.path(), "coordinating"))
            .unwrap()
            .starts_with('#')
    );
}

/// The fixture's class rows with the agent facet of the class `class` taken away.
fn without_facet(d: &Path, class: &str) {
    let rows = fs::read_to_string(d.join("registry/classes.toml")).unwrap();
    let facet = if class == "reviewer" {
        "agent = \"reviewing\"\n"
    } else {
        "agent = \"coordinating\"\n"
    };
    put(d, "registry/classes.toml", &rows.replace(facet, ""));
}

#[test]
fn a_file_the_record_holds_and_no_class_names_is_taken_away() {
    let d = tree();
    render(d.path());
    tick();
    without_facet(d.path(), "reviewer");
    let report = render(d.path());
    // Mutation: a file the record holds left in the directory, offered to every session.
    assert_eq!(names(&report, "removed"), ["reviewing"], "{report}");
    assert!(!agent(d.path(), "reviewing").exists());
    assert!(agent(d.path(), "coordinating").is_file());
    assert_eq!(names(&report, "unnamed"), ["reviewing"]);
    assert!(names(&report, "unclaimed").is_empty(), "{report}");
    let held: toml::Table = fs::read_to_string(record(d.path()))
        .unwrap()
        .parse()
        .unwrap();
    assert!(
        !held["written"]
            .as_table()
            .unwrap()
            .contains_key("reviewing"),
        "the record still holds it: {held}"
    );
}

#[test]
fn a_file_the_record_holds_whose_bytes_changed_is_reported_and_left() {
    let d = tree();
    render(d.path());
    fs::write(agent(d.path(), "reviewing"), "somebody's edit\n").unwrap();
    tick();
    without_facet(d.path(), "reviewer");
    let report = render(d.path());
    // Mutation: a removal that does not compare the bytes with the record's digest takes away
    // what a person wrote.
    assert!(names(&report, "removed").is_empty(), "{report}");
    assert_eq!(names(&report, "unclaimed"), ["reviewing"], "{report}");
    assert_eq!(
        fs::read_to_string(agent(d.path(), "reviewing")).unwrap(),
        "somebody's edit\n"
    );
}

#[test]
fn a_file_no_record_holds_is_reported_and_left_and_with_the_record_removed_so_is_each() {
    let d = tree();
    render(d.path());
    put(
        d.path(),
        ".claude/agents/pike.md",
        "an identity's definition\n",
    );
    put(d.path(), ".claude/agents/gone.md", "put by hand\n");
    tick();
    without_facet(d.path(), "reviewer");
    // With the record removed, the file it held is reported and left like any other.
    fs::remove_file(record(d.path())).unwrap();
    let report = render(d.path());
    // Mutation: a removal made without the record, or an identity's definition reported stray.
    assert!(names(&report, "removed").is_empty(), "{report}");
    assert_eq!(
        names(&report, "unclaimed"),
        ["gone", "reviewing"],
        "{report}"
    );
    assert!(agent(d.path(), "reviewing").is_file());
    assert!(agent(d.path(), "pike").is_file());
    assert!(agent(d.path(), "gone").is_file());
    assert!(
        record(d.path()).is_file(),
        "the next generation records afresh"
    );
}

// Mutation: a record that does not read refusing the run fails `render`'s success; one read as
// though it held nothing it says takes nothing away but names no cause, which fails the `unread`
// line; one whose digest reads from any string takes the file away as homma's, which fails the
// empty `removed`. The same for each value that is no digest and for a file that is no TOML.
#[test]
fn a_record_that_does_not_read_is_begun_afresh_and_each_file_it_held_is_named_and_left() {
    let probe = tree();
    render(probe.path());
    let good = blake3::hash(&fs::read(agent(probe.path(), "reviewing")).unwrap())
        .to_hex()
        .to_string();
    let cases = [
        ("no TOML", None, "does not read"),
        (
            "no digest",
            Some("not-a-digest".to_string()),
            "is no digest",
        ),
        (
            "a digest short of a character",
            Some(good[.. 63].to_string()),
            "is no digest",
        ),
        (
            "an uppercase digest",
            Some(good.to_uppercase()),
            "is no digest",
        ),
    ];
    for (case, digest, why) in cases {
        let d = tree();
        render(d.path());
        let held = fs::read_to_string(record(d.path())).unwrap();
        assert!(held.contains(&good), "{case}: {held}");
        let spoilt = match digest {
            Some(bad) => held.replace(&good, &bad),
            None => "not = [toml\n".to_string(),
        };
        fs::write(record(d.path()), &spoilt).unwrap();
        tick();
        without_facet(d.path(), "reviewer");
        let report = render(d.path());
        let unread = report["unread"].as_str().unwrap_or_default();
        assert!(
            unread.contains("generated.toml does not read") && unread.contains(why),
            "{case}: {report}"
        );
        assert!(names(&report, "removed").is_empty(), "{case}: {report}");
        assert_eq!(
            names(&report, "unclaimed"),
            ["reviewing"],
            "{case}: {report}"
        );
        assert!(agent(d.path(), "reviewing").is_file(), "{case}");
        let now = fs::read_to_string(record(d.path())).unwrap();
        assert_ne!(now, spoilt, "{case}: the record is written afresh");
        let afresh: toml::Table = now.parse().unwrap();
        assert!(afresh.contains_key("engine"), "{case}: {now}");
    }
}

// Mutation: a read of the record that fails for a cause that is not its text, taken as a record
// that does not read, is begun afresh and said so, which fails the words; the write that follows
// then fails on the directory.
#[test]
fn a_record_that_cannot_be_read_is_said_so_and_never_begun_afresh() {
    let d = tree();
    render(d.path());
    fs::remove_file(record(d.path())).unwrap();
    fs::create_dir_all(record(d.path())).unwrap();
    let out = support::bin()
        .arg("--config")
        .arg(d.path().join("homma.toml"))
        .args(["agents", "render"])
        .output()
        .unwrap();
    let said = text(&out);
    assert!(!out.status.success(), "{said}");
    assert!(
        said.contains("generated.toml cannot be read") && !said.contains("begun afresh"),
        "{said}"
    );
}

#[test]
fn the_directory_is_kept_where_no_class_has_a_facet() {
    let d = tree();
    render(d.path());
    tick();
    without_facet(d.path(), "reviewer");
    without_facet(d.path(), "coordinator");
    let report = render(d.path());
    // Mutation: an emptied directory removed with its last file.
    assert_eq!(
        names(&report, "removed"),
        ["coordinating", "reviewing"],
        "{report}"
    );
    assert!(d.path().join(".claude/agents").is_dir());
}

#[test]
fn a_tree_that_is_no_git_work_tree_keeps_no_record_and_takes_nothing_away() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "homma.toml", MANIFEST);
    put(d.path(), "registry/classes.toml", CLASSES);
    for n in ["coordinating", "reviewing"] {
        put(
            d.path(),
            &format!(".shared/agents/{n}.md.tmpl"),
            &persona(n, "Body of"),
        );
    }
    // A directory that is no git work tree holds no binding record, so no seat is bound there and
    // it is given no file; a file in it is put by hand.
    put(d.path(), ".claude/agents/reviewing.md", "by hand\n");
    tick();
    let first = render(d.path());
    let second = render(d.path());
    // Mutation: a record kept where there is no git directory, or a run that skips by it.
    assert!(names(&first, "made").is_empty(), "{first}");
    assert!(names(&second, "made").is_empty(), "{second}");
    assert_eq!(names(&second, "unclaimed"), ["reviewing"], "{second}");
    assert!(!d.path().join(".git").exists());
    without_facet(d.path(), "reviewer");
    let third = render(d.path());
    assert!(names(&third, "removed").is_empty(), "{third}");
    assert_eq!(
        fs::read_to_string(agent(d.path(), "reviewing")).unwrap(),
        "by hand\n"
    );
}

// Mutation: a generation that gives every class's file whatever is bound writes both files for a
// session with no binding, and one that does not take away what the record holds leaves them.
#[test]
fn a_session_with_no_binding_is_written_none_and_the_recorded_files_are_taken_away() {
    let d = tree();
    render(d.path());
    assert!(agent(d.path(), "coordinating").is_file());
    tick();
    fs::remove_file(d.path().join(".git/homma/seat.toml")).unwrap();
    let report = render(d.path());
    assert_eq!(
        names(&report, "removed"),
        ["coordinating", "reviewing"],
        "{report}"
    );
    assert!(names(&report, "agents").is_empty(), "{report}");
    assert!(!agent(d.path(), "coordinating").exists());
    assert!(!agent(d.path(), "reviewing").exists());
    let again = render(d.path());
    assert!(names(&again, "made").is_empty(), "{again}");
}

// Mutation: a generation whose record holds no entry of the set it was given, or one that does
// not compare it, finds nothing moved after another seat is bound over rows that did not change,
// and leaves the file the new seat is not given.
#[test]
fn binding_another_seat_over_rows_that_did_not_change_makes_the_files_again() {
    let d = tree();
    let first = render(d.path());
    assert_eq!(names(&first, "agents"), ["coordinating", "reviewing"]);
    tick();
    let out = support::seats::seat(d.path(), Some("review"), &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    let second = render(d.path());
    assert_eq!(names(&second, "agents"), ["reviewing"], "{second}");
    assert_eq!(names(&second, "removed"), ["coordinating"], "{second}");
    assert!(second["full"].as_bool().unwrap(), "{second}");
    assert!(!agent(d.path(), "coordinating").exists());
    assert!(agent(d.path(), "reviewing").is_file());
    let held: toml::Table = fs::read_to_string(record(d.path()))
        .unwrap()
        .parse()
        .unwrap();
    assert!(held.contains_key("given"), "{held}");
}

#[test]
fn two_generations_at_once_leave_whole_files_and_none_staged() {
    let d = tree();
    let spawn = || {
        std::process::Command::new(support::bin().get_program())
            .arg("--config")
            .arg(d.path().join("homma.toml"))
            .args(["agents", "render"])
            .spawn()
            .unwrap()
    };
    // Eight runs started together over one directory, so a write made without the lock of the
    // directory meets another's within the tick.
    let mut runs: Vec<_> = (0 .. 8).map(|_| spawn()).collect();
    // Mutation: a write without the lock of the directory leaves a staged file beside the target,
    // a record the other run half wrote, or a run refused on the directory another made, which
    // fails a run's exit or the listing below.
    for run in &mut runs {
        assert!(run.wait().unwrap().success());
    }
    for name in ["coordinating", "reviewing"] {
        let text = fs::read_to_string(agent(d.path(), name)).unwrap();
        assert!(text.ends_with(&format!("Body of {name}.\n")), "{text}");
    }
    let listed: Vec<String> = fs::read_dir(d.path().join(".claude/agents"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(listed.len(), 2, "{listed:?}");
    assert!(
        fs::read_to_string(record(d.path()))
            .unwrap()
            .parse::<toml::Table>()
            .is_ok()
    );
}
