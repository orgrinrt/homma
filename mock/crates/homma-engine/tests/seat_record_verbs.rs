//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A binding record of an earlier form is refused by every verb that answers from it, with the line
//! that a start that binds writes it again, and a start that binds writes it again.

mod support;

use std::path::Path;

use support::seats::{put, record_path, seat, text};
use support::start::{at, said};
use support::steps::{held, marks, ran, wait, with_own};
use support::surface::{config, over, present, put_value};

/// The record as a build that held no `plan` of the composed seat wrote it: the record's own rule
/// is to refuse such a record, never to read a missing field as none.
fn of_an_earlier_build(root: &Path) {
    let path = record_path(root);
    let mut table: toml::Table = toml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let composed = table
        .get_mut("composed")
        .and_then(toml::Value::as_table_mut)
        .unwrap();
    assert!(composed.remove("plan").is_some(), "a bind writes the plan");
    let rel = path
        .strip_prefix(root)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    put(root, &rel, &toml::to_string(&table).unwrap());
}

/// `homma <args>` over the content repository at `root`.
fn homma(root: &Path, args: &[&str]) -> std::process::Output {
    std::fs::create_dir_all(config(root)).unwrap();
    let mut cmd = support::bin();
    cmd.arg("--config")
        .arg(root.join("homma.toml"))
        .args(args)
        .env("CLAUDE_CONFIG_DIR", config(root));
    cmd.output().unwrap()
}

#[test]
fn a_binding_record_of_an_earlier_form_is_refused_by_every_verb_answering_from_it() {
    let d = present();
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    of_an_earlier_build(d.path());
    // `rules` reads the corpus of the rules before the record.
    std::fs::create_dir_all(d.path().join(".shared/rules")).unwrap();
    let places = [
        config(d.path()).join("settings.json"),
        d.path().join(".claude/settings.local.json"),
        config(d.path()).join("homma/written.toml"),
    ];
    let before: Vec<Vec<u8>> = places.iter().map(|p| std::fs::read(p).unwrap()).collect();
    put(d.path(), "against.json", "{}");
    let against = d.path().join("against.json");
    // `surface show` and `by-hand` print the rows and answer nothing from the record.
    let verbs: [(&str, std::process::Output); 8] = [
        ("rules render", homma(d.path(), &["rules", "render"])),
        (
            "seat may-dispatch",
            seat(d.path(), None, &["may-dispatch", "building"]),
        ),
        // Mutation: `seat denied` answering from the rows at the head where the record does not
        // read, or reading the record's error as no binding, prints nothing and exits 0.
        ("seat denied", seat(d.path(), None, &["denied"])),
        ("seat given", seat(d.path(), None, &["given"])),
        (
            "seat given --against",
            seat(d.path(), None, &[
                "given",
                "--against",
                against.to_str().unwrap(),
            ]),
        ),
        ("surface write", over(d.path(), &["write"])),
        ("surface check", over(d.path(), &["check"])),
        ("surface put", put_value(d.path(), "threshold", "4321")),
    ];
    for (verb, out) in verbs {
        let said = text(&out);
        // Mutation: a verb that reads a missing field as none answers, and fails here; a line that
        // names another repair than the start that binds fails on its sentence; `seat given`
        // answering from the rows at the head where the record does not read prints the seat and
        // exits 0.
        assert!(!out.status.success(), "{verb}: {said}");
        assert!(
            said.contains("binding record") && said.contains("does not read"),
            "{verb} names the record: {said}"
        );
        assert!(
            said.contains("a start that binds writes it again"),
            "{verb} names the repair: {said}"
        );
    }
    let after: Vec<Vec<u8>> = places.iter().map(|p| std::fs::read(p).unwrap()).collect();
    assert_eq!(after, before, "no verb writes anything");
}

#[test]
fn a_start_that_keeps_the_binding_over_a_record_of_an_earlier_form_is_refused_at_the_surface() {
    let d = with_own(&[marks("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    // The start's steps run on after it, so what they wrote is read once they have ended.
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let steps_before = ran(d.path());
    assert_eq!(steps_before, ["a"], "the start that binds ran its step");
    of_an_earlier_build(d.path());
    let kept = at(d.path(), "resume");
    // Mutation: a start that goes on past the refusal of the surface exits 0 and leaves the calls
    // passing.
    assert_eq!(kept.status.code(), Some(1), "{}", said(&kept));
    let blocked = held(d.path());
    assert_eq!(blocked.status.code(), Some(2), "{}", said(&blocked));
    let line = text(&blocked);
    // Mutation: a record that says the start was refused elsewhere, or a line that names no repair,
    // fails on these words.
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(
        line.contains("refused at the surface") && line.contains("a start that binds"),
        "{line}"
    );
    assert_eq!(
        ran(d.path()),
        steps_before,
        "no step runs after the refusal"
    );
    // The refusal stands across another start that keeps the binding, and a start that binds ends it.
    assert_eq!(at(d.path(), "resume").status.code(), Some(1));
    assert_eq!(held(d.path()).status.code(), Some(2));
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(held(d.path()).status.code(), Some(0));
}

#[test]
fn a_start_that_keeps_the_binding_over_a_key_the_guard_refuses_is_refused_at_the_surface() {
    let d = with_own(&[marks("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    // A hand edit of the record: a guarded list under no entry of the guard.
    let path = record_path(d.path());
    let mut table: toml::Table = toml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let mut lists = table["composed"]["lists"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    lists.push(
        toml::from_str::<toml::Value>(
            "key = [\"noGuardedEntryHoldsThis\"]\nshape = \"items\"\nallowed = {}\ndenied = {}\n",
        )
        .unwrap(),
    );
    table
        .get_mut("composed")
        .and_then(toml::Value::as_table_mut)
        .unwrap()
        .insert("lists".to_string(), toml::Value::Array(lists));
    std::fs::write(&path, toml::to_string(&table).unwrap()).unwrap();
    let kept = at(d.path(), "resume");
    // Mutation: a start that goes on past the surface's write exiting 1 exits 0 and leaves the
    // calls passing, which fails the exit and the held lines.
    assert_eq!(kept.status.code(), Some(1), "{}", said(&kept));
    assert!(
        said(&kept).contains("under no setting entry of the guard"),
        "the write's refusal is printed: {}",
        said(&kept)
    );
    let calls = held(d.path());
    assert_eq!(calls.status.code(), Some(2), "{}", said(&calls));
    assert!(
        said(&calls).contains("under no setting entry of the guard"),
        "held names the first cause: {}",
        said(&calls)
    );
}

#[test]
fn a_start_that_binds_writes_a_binding_record_of_an_earlier_form_again() {
    let d = with_own(&[marks("a", "")]);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    of_an_earlier_build(d.path());
    let refused = seat(d.path(), None, &["may-dispatch", "building"]);
    assert!(!refused.status.success(), "{}", text(&refused));
    // Mutation: a start that keeps the record as it is, or a bind that reads the old form, leaves
    // the verb refusing, and fails here.
    let again = at(d.path(), "startup");
    assert_eq!(again.status.code(), Some(0), "{}", said(&again));
    let read = text(&seat(d.path(), None, &["may-dispatch", "building"]));
    assert!(
        !read.contains("does not read") && read.contains("may not dispatch"),
        "the seat answers from the record: {read}"
    );
}
