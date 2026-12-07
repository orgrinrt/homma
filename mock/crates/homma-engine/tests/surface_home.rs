//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Two clones on one home bound to two seats: the home's user settings are
//! one seat's at a time, the last start's, and the other clone's next verb
//! says so in one line until a start there takes them back.

mod support;

use std::path::Path;

use support::bin;
use support::seats::{put, run_git, seat, text};
use support::surface::{VARIABLES, present};

/// The line a clone's verb prints when the home's settings are another
/// seat's.
const MOVED: &str = "another seat's";

/// The keys the builder's seat gives the user settings that the reader's
/// does not, each a path.
const BUILDER_ONLY: [&[&str]; 5] =
    [&["effort"], &["voice", "tone"], &["env", "FIXTURE_TURNS"], &["shownTools"], &[
        "enabledPlugins",
    ]];

/// `homma surface <args>` over the clone at `root`, the host's config
/// directory `home` shared by both clones.
fn over(root: &Path, home: &Path, args: &[&str]) -> std::process::Output {
    let mut cmd = bin();
    cmd.arg("--config")
        .arg(root.join("homma.toml"))
        .arg("surface")
        .args(args)
        .env("CLAUDE_CONFIG_DIR", home)
        .env("FIXTURE_REGION", "north")
        .env("FIXTURE_TOKEN", "x");
    for name in VARIABLES {
        if name != "FIXTURE_REGION" && name != "FIXTURE_TOKEN" {
            cmd.env_remove(name);
        }
    }
    cmd.output().unwrap()
}

/// The fixture with the role `reader` bound, on a seat of the class
/// `reading` alone.
fn reader() -> tempfile::TempDir {
    let d = present();
    let manifest = d.path().join("homma.toml");
    let text_of = std::fs::read_to_string(&manifest)
        .unwrap()
        .replace("role = \"builder\"", "role = \"reader\"");
    std::fs::write(&manifest, text_of).unwrap();
    let classes = d.path().join("registry/classes.toml");
    let mut rows = std::fs::read_to_string(&classes).unwrap();
    rows.push_str(
        "\n[[seat]]\nid = \"reader_seat\"\ndescription = \"The reader's \
         seat.\"\nclasses = [\"reading\"]\n\n[[role]]\nid = \"reader\"\ndescription = \"Starts \
         on the seat `reader_seat`.\"\nseat = \"reader_seat\"\n",
    );
    std::fs::write(&classes, rows).unwrap();
    run_git(d.path(), &["commit", "-qam", "a reader"]);
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    d
}

/// The fixture with the role `role` bound, a role naming `classes`, so its
/// seat is formed of them and recorded as `formed`.
fn formed(role: &str, classes: &str) -> tempfile::TempDir {
    let d = present();
    let manifest = d.path().join("homma.toml");
    let text_of = std::fs::read_to_string(&manifest)
        .unwrap()
        .replace("role = \"builder\"", &format!("role = \"{role}\""));
    std::fs::write(&manifest, text_of).unwrap();
    let rows = d.path().join("registry/classes.toml");
    let mut text_of = std::fs::read_to_string(&rows).unwrap();
    text_of.push_str(&format!(
        "\n[[role]]\nid = \"{role}\"\ndescription = \"Formed.\"\nclasses = [{classes}]\n"
    ));
    std::fs::write(&rows, text_of).unwrap();
    run_git(d.path(), &["commit", "-qam", "a formed role"]);
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    d
}

/// The user settings of the shared home, parsed.
fn user(home: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(home.join("settings.json")).unwrap()).unwrap()
}

/// Whether `v` holds a key at `path`.
fn holds(v: &serde_json::Value, path: &[&str]) -> bool {
    let mut at = v;
    for level in path {
        match at.get(level) {
            Some(next) => at = next,
            None => return false,
        }
    }
    true
}

/// A start in the clone at `root`: `write`, then `check`, both run; the
/// lines `check` printed.
fn start(root: &Path, home: &Path) -> String {
    let out = over(root, home, &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    let out = over(root, home, &["check"]);
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn the_last_start_wins_the_home_and_the_other_clone_says_so_until_it_starts_again() {
    let home = tempfile::tempdir().unwrap();
    let first = present();
    let second = reader();
    let said = start(first.path(), home.path());
    assert!(!said.contains(MOVED), "{said}");
    let held = user(home.path());
    for path in BUILDER_ONLY {
        assert!(holds(&held, path), "{path:?} in {held}");
    }

    let said = start(second.path(), home.path());
    assert!(!said.contains(MOVED), "{said}");
    let held = user(home.path());
    for path in BUILDER_ONLY {
        assert!(!holds(&held, path), "{path:?} kept in {held}");
    }
    for path in [&["greeting"][..], &["fixtureModel"], &["permissions", "allow"]] {
        assert!(holds(&held, path), "{path:?} taken from {held}");
    }

    let out = over(first.path(), home.path(), &["check"]);
    let said = String::from_utf8(out.stdout).unwrap();
    assert_eq!(said.matches(MOVED).count(), 1, "{said}");

    let said = start(first.path(), home.path());
    assert!(!said.contains(MOVED), "{said}");
    let held = user(home.path());
    for path in BUILDER_ONLY {
        assert!(holds(&held, path), "{path:?} not restored in {held}");
    }
}

#[test]
fn two_seats_formed_of_two_roles_are_two_seats_to_the_home() {
    let home = tempfile::tempdir().unwrap();
    let first = formed("maker", "\"building\", \"reading\"");
    let second = formed("viewer", "\"reading\"");
    start(first.path(), home.path());
    let said = start(second.path(), home.path());
    assert!(!said.contains(MOVED), "{said}");
    let out = over(first.path(), home.path(), &["check"]);
    let said = String::from_utf8(out.stdout).unwrap();
    assert_eq!(said.matches(MOVED).count(), 1, "{said}");
}

/// `homma surface write` over the clone at `root`, started and left running.
fn write_started(root: &Path, home: &Path) -> std::process::Child {
    let mut cmd = std::process::Command::new(assert_cmd::cargo::cargo_bin("homma-engine"));
    cmd.arg("--config")
        .arg(root.join("homma.toml"))
        .args(["surface", "write"])
        .env("CLAUDE_CONFIG_DIR", home)
        .env("FIXTURE_REGION", "north")
        .env("FIXTURE_TOKEN", "x")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    for name in VARIABLES {
        if name != "FIXTURE_REGION" && name != "FIXTURE_TOKEN" {
            cmd.env_remove(name);
        }
    }
    cmd.spawn().unwrap()
}

#[test]
fn a_write_between_another_write_s_two_places_leaves_the_home_named_for_the_last_write_of_it() {
    let home = tempfile::tempdir().unwrap();
    let first = present();
    let second = reader();
    // The first clone's local file's directory held, so its write stops
    // once it has written the user settings and before its second place.
    let claude = first.path().join(".claude");
    std::fs::create_dir_all(&claude).unwrap();
    let held = std::fs::File::open(&claude).unwrap();
    held.lock().unwrap();
    let mut writing = write_started(first.path(), home.path());
    while !home.path().join("settings.json").is_file()
        || !holds(&user(home.path()), BUILDER_ONLY[0])
    {
        assert!(
            writing.try_wait().unwrap().is_none(),
            "the first write ended before it wrote the user settings"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    // The second clone's write of the user settings lands after the first's.
    let said = start(second.path(), home.path());
    assert!(!said.contains(MOVED), "{said}");
    held.unlock().unwrap();
    drop(held);
    let out = writing.wait_with_output().unwrap();
    assert!(out.status.success(), "{}", text(&out));
    // The user settings are the second seat's, the last write of them, and
    // the home's record names it: the first clone's next verb says so, and
    // the second's says nothing.
    for path in BUILDER_ONLY {
        assert!(!holds(&user(home.path()), path), "{path:?}");
    }
    assert_eq!(moved(first.path(), home.path()), 1);
    assert_eq!(moved(second.path(), home.path()), 0);
}

/// `homma surface put <id>` over the clone at `root`, with `value` on
/// standard input, the host's config directory `home`.
fn put_over(root: &Path, home: &Path, id: &str, value: &str) -> std::process::Output {
    bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["surface", "put", id])
        .env("CLAUDE_CONFIG_DIR", home)
        .write_stdin(value)
        .output()
        .unwrap()
}

/// How many times `homma surface check` over the clone at `root` prints the
/// home's line.
fn moved(root: &Path, home: &Path) -> usize {
    let out = over(root, home, &["check"]);
    String::from_utf8(out.stdout)
        .unwrap()
        .matches(MOVED)
        .count()
}

#[test]
fn a_put_on_another_seat_s_home_writes_it_and_leaves_the_home_named_and_a_write_takes_it_back() {
    let home = tempfile::tempdir().unwrap();
    let first = present();
    put(
        first.path(),
        "registry/produced.toml",
        "[[surface_key]]\nid = \"threshold\"\nkey = [\"FIXTURE_THRESHOLD\"]\nform = \
         \"variable\"\nproduced = true\nmiss = \"report\"\n",
    );
    run_git(first.path(), &["add", "registry"]);
    run_git(first.path(), &["commit", "-qm", "a produced row"]);
    let out = seat(first.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    let second = reader();
    start(first.path(), home.path());
    start(second.path(), home.path());

    let out = put_over(first.path(), home.path(), "threshold", "4321");
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(text(&out).matches(MOVED).count(), 1, "{}", text(&out));
    assert_eq!(user(home.path())["env"]["FIXTURE_THRESHOLD"], "4321");
    // The home's record still names the second clone and its seat.
    assert_eq!(moved(first.path(), home.path()), 1);
    assert_eq!(moved(second.path(), home.path()), 0);
    for path in BUILDER_ONLY {
        assert!(!holds(&user(home.path()), path), "{path:?}");
    }

    let out = over(first.path(), home.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains(MOVED), "{}", text(&out));
    assert_eq!(moved(first.path(), home.path()), 0);
    assert_eq!(moved(second.path(), home.path()), 1);
}

/// The verbs that are a clone's next verb after a start: each prints the
/// home's line, on whichever stream it prints. `put` is asked of a row that is
/// not produced, so it writes nothing and the home stays the other seat's.
const NEXT_VERBS: [&[&str]; 4] = [
    &["surface", "check"],
    &["surface", "put", "greeting"],
    &["seat", "may-dispatch", "building"],
    &["rules", "render"],
];

#[test]
fn the_other_clone_s_next_verb_says_so_whichever_verb_it_is() {
    let home = tempfile::tempdir().unwrap();
    let first = present();
    put(
        first.path(),
        ".shared/rules/everyone.md.tmpl",
        "---\ntopics: [everyone]\nfires: \"when it fires\"\nkind: reflex\n---\n\n# everyone\n\nThe \
         card.\n",
    );
    run_git(first.path(), &["add", ".shared"]);
    run_git(first.path(), &["commit", "-qm", "a card"]);
    let second = reader();
    start(first.path(), home.path());
    start(second.path(), home.path());
    for verb in NEXT_VERBS {
        let out = bin()
            .arg("--config")
            .arg(first.path().join("homma.toml"))
            .args(verb)
            .env("CLAUDE_CONFIG_DIR", home.path())
            .env("FIXTURE_REGION", "north")
            .env("FIXTURE_TOKEN", "x")
            .write_stdin("\"later\"")
            .output()
            .unwrap();
        assert_eq!(
            text(&out).matches(MOVED).count(),
            1,
            "{verb:?}: {}",
            text(&out)
        );
    }
    let out = over(first.path(), home.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains(MOVED), "{}", text(&out));
}
