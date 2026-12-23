//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The binding record holds the key rows and the hook rows the start read, and
//! the record of a place holds the keys and the registrations of the user
//! settings a write set.

mod support;

use std::path::Path;

use support::seats::{run_git, seat, text};
use support::surface::{config, edit, over, present, user};

/// The project's local settings a run over `root` wrote, parsed.
fn local(root: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(root.join(".claude/settings.local.json")).unwrap())
        .unwrap()
}

/// `homma surface write` over `root`, which passes.
fn written(root: &Path) {
    let out = over(root, &["write"]);
    assert!(out.status.success(), "{}", text(&out));
}

#[test]
fn a_key_row_s_value_committed_after_the_start_is_written_only_after_a_new_start() {
    let d = present();
    written(d.path());
    assert_eq!(user(d.path())["fixtureModel"], "fixture-model");
    assert_eq!(local(d.path())["fixtureModel"], "fixture-model");
    edit(
        d.path(),
        "registry/tables.toml",
        "\"fixture-model\"",
        "\"edited-model\"",
    );
    run_git(d.path(), &["commit", "-qam", "a value changed"]);
    written(d.path());
    assert_eq!(user(d.path())["fixtureModel"], "fixture-model");
    assert_eq!(local(d.path())["fixtureModel"], "fixture-model");
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    written(d.path());
    assert_eq!(user(d.path())["fixtureModel"], "edited-model");
    assert_eq!(local(d.path())["fixtureModel"], "edited-model");
}

/// The registrations the record of the user settings holds, each its event,
/// its matcher where it holds one, and its command.
fn recorded(root: &Path) -> Vec<(String, Option<String>, String)> {
    let text = std::fs::read_to_string(config(root).join("homma/written.toml")).unwrap();
    let held: toml::Table = toml::from_str(&text).unwrap();
    held.get("registrations")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .map(|r| {
            let field = |f: &str| r.get(f).and_then(toml::Value::as_str).map(str::to_string);
            (
                field("event").unwrap(),
                field("matcher"),
                field("command").unwrap(),
            )
        })
        .collect()
}

/// Every command the user settings register on `event`.
fn registered(root: &Path, event: &str) -> Vec<String> {
    user(root)["hooks"][event]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|g| g["hooks"].as_array().into_iter().flatten())
        .filter_map(|h| h["command"].as_str().map(str::to_string))
        .collect()
}

/// A registration of nobody's on `Stop`, its command outside the workspace.
const NOBODY_S: &str = "/elsewhere/own";

#[test]
fn the_record_of_the_user_settings_holds_each_registration_and_a_write_takes_one_no_row_gives() {
    let d = present();
    written(d.path());
    let greet = d.path().join("scripts/greet").display().to_string();
    let watch = d.path().join("scripts/watch").display().to_string();
    let held = recorded(d.path());
    assert!(
        held.iter()
            .any(|(e, _, c)| e == "SessionStart" && c.starts_with(&greet)),
        "{held:?}"
    );
    assert!(
        held.iter().any(|(e, m, c)| {
            e == "PreToolUse" && m.as_deref() == Some("Bash") && c.starts_with(&watch)
        }),
        "{held:?}"
    );
    assert_eq!(held.len(), 2, "{held:?}");

    let file = config(d.path()).join("settings.json");
    let mut v = user(d.path());
    v["hooks"]["Stop"] =
        serde_json::json!([{ "hooks": [{ "type": "command", "command": NOBODY_S }] }]);
    v["nobodysKey"] = serde_json::json!(1);
    std::fs::write(&file, serde_json::to_string_pretty(&v).unwrap()).unwrap();

    edit(
        d.path(),
        "homma.toml",
        "[[agent.hooks.SessionStart]]\nplace = \"user\"\nrun = \"scripts/greet\"\nargs = \
         [\"--quiet\", \"it's here\"]\nhandler = { timeout = 30 }\n",
        "",
    );
    run_git(d.path(), &["commit", "-qam", "the greeting taken out"]);
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    written(d.path());
    assert!(
        registered(d.path(), "SessionStart").is_empty(),
        "{}",
        user(d.path())
    );
    assert!(
        registered(d.path(), "PreToolUse")
            .iter()
            .any(|c| c.starts_with(&watch))
    );
    assert_eq!(registered(d.path(), "Stop"), [NOBODY_S]);
    assert_eq!(user(d.path())["nobodysKey"], 1);
    let held = recorded(d.path());
    assert!(held.iter().all(|(e, ..)| e == "PreToolUse"), "{held:?}");
}

// Mutation that fails it: the registration written with no field of the row's handler, or one that
// stands left as it was.
#[test]
fn a_failure_rule_added_to_a_registered_guard_is_written_onto_its_registration() {
    let d = present();
    written(d.path());
    let guard = || user(d.path())["hooks"]["PreToolUse"][0]["hooks"].clone();
    assert!(guard()[0].get("onFailure").is_none(), "{}", guard());
    edit(
        d.path(),
        "homma.toml",
        "run = \"scripts/watch\"",
        "run = \"scripts/watch\"\nhandler = { timeout = 5, onFailure = \"block\" }",
    );
    run_git(d.path(), &[
        "commit",
        "-qam",
        "the guard refuses where it fails",
    ]);
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    written(d.path());
    let hooks = guard();
    assert_eq!(hooks.as_array().map(Vec::len), Some(1), "{hooks}");
    assert_eq!(hooks[0]["onFailure"], "block", "{hooks}");
    assert_eq!(hooks[0]["timeout"], 5, "{hooks}");
}

#[test]
fn a_person_s_registration_under_the_workspace_root_the_record_does_not_hold_is_kept() {
    let d = present();
    written(d.path());
    let mine = d.path().join("scripts/mine").display().to_string();
    let file = config(d.path()).join("settings.json");
    let mut v = user(d.path());
    v["hooks"]["Notification"] =
        serde_json::json!([{ "hooks": [{ "type": "command", "command": mine }] }]);
    std::fs::write(&file, serde_json::to_string_pretty(&v).unwrap()).unwrap();
    written(d.path());
    assert_eq!(
        registered(d.path(), "Notification"),
        std::slice::from_ref(&mine)
    );
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    written(d.path());
    assert_eq!(
        registered(d.path(), "Notification"),
        std::slice::from_ref(&mine)
    );
    assert!(
        recorded(d.path()).iter().all(|(_, _, c)| *c != mine),
        "{:?}",
        recorded(d.path())
    );
}

#[test]
fn a_user_hook_row_with_no_matcher_is_registered_with_none_and_one_with_a_matcher_with_it() {
    let d = present();
    written(d.path());
    let v = user(d.path());
    let start = &v["hooks"]["SessionStart"][0];
    assert!(start.get("matcher").is_none(), "{v}");
    assert_eq!(v["hooks"]["PreToolUse"][0]["matcher"], "Bash", "{v}");
    let held = recorded(d.path());
    assert!(
        held.iter()
            .any(|(e, m, _)| e == "SessionStart" && m.is_none()),
        "{held:?}"
    );
}

/// A guarded list's key added to the binding record by hand that lies under
/// no setting entry of the guard, with an item carrying a sentinel.
const HAND_EDITED: &str = "\n[[composed.lists]]\nkey = [\"fixtureNote\"]\nshape = \
                           \"items\"\n\n[composed.lists.allowed]\nSENTINEL_item = \
                           [\"building\"]\n\n[composed.lists.denied]\n";

#[test]
fn a_binding_record_holding_no_key_rows_or_denial_rows_field_is_refused_and_a_new_start_writes_it_again()
 {
    // Fails if the record's read takes a missing field of the rows as none.
    for field in ["keys", "denials"] {
        let d = present();
        written(d.path());
        let places = [
            config(d.path()).join("settings.json"),
            d.path().join(".claude/settings.local.json"),
            config(d.path()).join("homma/written.toml"),
        ];
        let before: Vec<Vec<u8>> = places.iter().map(|p| std::fs::read(p).unwrap()).collect();
        // A record of a build that wrote no such rows into it.
        let record = support::seats::record_path(d.path());
        let mut held: toml::Table =
            toml::from_str(&std::fs::read_to_string(&record).unwrap()).unwrap();
        assert!(
            held.remove(field).is_some(),
            "the start recorded its {field}"
        );
        std::fs::write(&record, toml::to_string(&held).unwrap()).unwrap();
        let out = over(d.path(), &["write"]);
        assert!(!out.status.success(), "{field}: {}", text(&out));
        assert!(
            text(&out).contains("binding record"),
            "{field}: the refusal names the record: {}",
            text(&out)
        );
        let after: Vec<Vec<u8>> = places.iter().map(|p| std::fs::read(p).unwrap()).collect();
        assert_eq!(after, before, "{field}: nothing is written");
        let out = seat(d.path(), None, &["bind"]);
        assert!(out.status.success(), "{field}: {}", text(&out));
        written(d.path());
        assert_eq!(user(d.path())["fixtureModel"], "fixture-model");
    }
}

// Fails if the read of the record's denials takes a field a denial row does not hold.
#[test]
fn a_binding_record_holding_a_denial_of_a_form_a_row_does_not_take_is_refused_naming_the_denial() {
    let d = present();
    written(d.path());
    let record = support::seats::record_path(d.path());
    let mut held: toml::Table = toml::from_str(&std::fs::read_to_string(&record).unwrap()).unwrap();
    let denials = held
        .get_mut("denials")
        .and_then(toml::Value::as_array_mut)
        .unwrap();
    assert!(!denials.is_empty(), "the start recorded its denials");
    let first = denials[0].as_table_mut().unwrap();
    let id = first["id"].as_str().unwrap().to_string();
    first
        .get_mut("fields")
        .and_then(toml::Value::as_table_mut)
        .unwrap()
        .insert("sentinel_field".into(), true.into());
    std::fs::write(&record, toml::to_string(&held).unwrap()).unwrap();
    let out = over(d.path(), &["write"]);
    assert!(!out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains(&format!("the denial `{id}`")),
        "{}",
        text(&out)
    );
}

#[test]
fn a_write_record_of_an_earlier_build_is_refused_naming_the_way_on_and_nothing_is_written() {
    let d = present();
    support::seats::put(
        d.path(),
        "registry/produced.toml",
        "[[surface_key]]\nid = \"threshold\"\nkey = [\"FIXTURE_THRESHOLD\"]\nform = \
         \"variable\"\nproduced = true\nmiss = \"report\"\n",
    );
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &["commit", "-q", "-m", "a produced row"]);
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    written(d.path());
    // The record as an earlier build wrote it: each key by its path.
    let record = config(d.path()).join("homma/written.toml");
    std::fs::write(
        &record,
        "keys = [[\"fixtureModel\"], [\"env\", \"FIXTURE_REGION\"]]\n",
    )
    .unwrap();
    let places = [
        config(d.path()).join("settings.json"),
        d.path().join(".claude/settings.local.json"),
        record.clone(),
    ];
    let before: Vec<Vec<u8>> = places.iter().map(|p| std::fs::read(p).unwrap()).collect();
    for out in [
        over(d.path(), &["write"]),
        support::surface::put_value(d.path(), "threshold", "4321"),
        support::surface::over_in(d.path(), &["check"], &[
            ("FIXTURE_REGION", "north"),
            ("FIXTURE_TOKEN", "x"),
        ]),
    ] {
        let said = text(&out);
        assert_eq!(out.status.code(), Some(2), "{said}");
        assert!(
            said.contains(&format!("{}:1:1 does not read", record.display())),
            "{said}"
        );
        // Mutation: a line that names the record and no way on fails here.
        assert!(
            said.contains("removing it and writing again records afresh"),
            "the line says what to do: {said}"
        );
        assert!(
            said.contains("no row gives now") && said.contains("the person's"),
            "the line says what is then the person's: {said}"
        );
        let after: Vec<Vec<u8>> = places.iter().map(|p| std::fs::read(p).unwrap()).collect();
        assert_eq!(after, before, "nothing is written: {said}");
    }
    // Removed by hand, the next write records afresh: a key a row still gives is laid again, and a
    // key the record held that no row gives is left in its place.
    std::fs::remove_file(&record).unwrap();
    written(d.path());
    assert_eq!(user(d.path())["fixtureModel"], "fixture-model");
}

// Mutation: a refusal of a record that cannot be opened given the way on of one that does not parse
// fails the second assertion; one of a record that does not parse given none fails the test above.
#[test]
fn a_write_record_that_cannot_be_opened_is_refused_by_its_path_with_no_way_on() {
    let d = present();
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    written(d.path());
    let record = config(d.path()).join("homma/written.toml");
    std::fs::remove_file(&record).unwrap();
    std::fs::create_dir(&record).unwrap();
    let out = over(d.path(), &["write"]);
    let said = text(&out);
    assert_eq!(out.status.code(), Some(2), "{said}");
    assert!(
        said.contains(&format!("{} does not read: ", record.display())),
        "{said}"
    );
    assert!(
        !said.contains("removing it and writing again"),
        "a record that cannot be opened is not one of an earlier form: {said}"
    );
}

#[test]
fn a_list_key_read_back_from_the_binding_record_that_the_guard_refuses_reaches_no_place() {
    let d = present();
    written(d.path());
    let places = [
        config(d.path()).join("settings.json"),
        d.path().join(".claude/settings.local.json"),
        config(d.path()).join("homma/written.toml"),
    ];
    let before: Vec<Vec<u8>> = places.iter().map(|p| std::fs::read(p).unwrap()).collect();
    let record = support::seats::record_path(d.path());
    let mut held = std::fs::read_to_string(&record).unwrap();
    held.push_str(HAND_EDITED);
    std::fs::write(&record, held).unwrap();
    let out = over(d.path(), &["write"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let said = text(&out);
    assert!(
        said.contains("binding record"),
        "the refusal is said: {said}"
    );
    assert!(
        !said.contains("fixtureNote"),
        "a key the record's read gives reaches no line: {said}"
    );
    assert!(!said.contains("SENTINEL"), "{said}");
    let after: Vec<Vec<u8>> = places.iter().map(|p| std::fs::read(p).unwrap()).collect();
    assert_eq!(after, before, "nothing is written");
}

/// The record of the project's local settings of the tree at `root`, under the tree's own git
/// directory.
fn local_record(root: &Path) -> std::path::PathBuf {
    let dir = run_git(root, &["rev-parse", "--absolute-git-dir"]);
    Path::new(dir.trim()).join("homma/written.toml")
}

/// A fixture written once in its main tree, then its `model` row taken out and committed and the
/// seat bound again, and a linked worktree made after that commit, which holds the key the row gave
/// as a person's own. The two directories hold the main tree and the parent of the worktree.
fn main_and_linked() -> (tempfile::TempDir, tempfile::TempDir, std::path::PathBuf) {
    let d = present();
    written(d.path());
    assert!(
        std::fs::read_to_string(local_record(d.path()))
            .unwrap()
            .contains("fixtureModel"),
        "the main tree's write recorded the key its row gave"
    );
    edit(
        d.path(),
        "registry/tables.toml",
        "[[surface_key]]\nid = \"model\"\nkey = [\"fixtureModel\"]\nform = \"setting\"\ntext = \
         \"fixture-model\"\n\n",
        "",
    );
    run_git(d.path(), &["commit", "-qam", "the model row taken out"]);
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    let parent = tempfile::tempdir().unwrap();
    let linked = parent.path().join("linked");
    run_git(d.path(), &[
        "worktree",
        "add",
        "-q",
        "-b",
        "linked",
        linked.to_str().unwrap(),
    ]);
    std::fs::create_dir_all(linked.join(".claude")).unwrap();
    std::fs::write(
        linked.join(".claude/settings.local.json"),
        "{\"fixtureModel\": \"mine\"}\n",
    )
    .unwrap();
    (d, parent, linked)
}

// Mutation: a record that lies elsewhere than the common git directory for the clone's own tree
// fails the first assertion, and one that is also written beside the settings file fails the
// second.
#[test]
fn the_main_tree_keeps_the_record_in_the_common_directory() {
    let d = present();
    written(d.path());
    let record = d.path().join(".git/homma/written.toml");
    assert!(
        record.is_file(),
        "the record lies under the common git directory"
    );
    assert_eq!(
        local_record(d.path()),
        record,
        "the main tree's own git directory is the common one"
    );
    assert!(
        !d.path().join(".claude/homma").exists(),
        "no record beside the settings file"
    );
}

// Mutation: a worktree that reads the common record, or begins from a copy of it, takes the key the
// common record holds and no row gives out of the person's file, which fails the first assertion; a
// worktree that writes no record of its own fails the second.
#[test]
fn a_linked_worktree_begins_its_record_afresh_and_leaves_a_key_no_row_gives() {
    let (_main, _parent, linked) = main_and_linked();
    assert!(
        !local_record(&linked).exists(),
        "a worktree has no record before its first write"
    );
    written(&linked);
    assert_eq!(
        local(&linked)["fixtureModel"],
        "mine",
        "a key no row gives is left as the person's"
    );
    let own = std::fs::read_to_string(local_record(&linked)).unwrap();
    assert!(
        own.contains("tidyAfterDays"),
        "its record holds what its write set: {own}"
    );
    assert!(
        !own.contains("fixtureModel"),
        "and not the common record's keys: {own}"
    );
}

/// A fixture written in its main tree and in a linked worktree, so each holds the key the `model`
/// row gives in its local file and its own record, then the row taken out, committed and the seat
/// bound again. The directories hold the main tree and the parent of the worktree.
fn both_written_then_the_row_goes() -> (tempfile::TempDir, tempfile::TempDir, std::path::PathBuf) {
    let d = present();
    let parent = tempfile::tempdir().unwrap();
    let linked = parent.path().join("linked");
    run_git(d.path(), &[
        "worktree",
        "add",
        "-q",
        "-b",
        "linked",
        linked.to_str().unwrap(),
    ]);
    for tree in [d.path(), linked.as_path()] {
        written(tree);
        assert_eq!(local(tree)["fixtureModel"], "fixture-model");
    }
    edit(
        d.path(),
        "registry/tables.toml",
        "[[surface_key]]\nid = \"model\"\nkey = [\"fixtureModel\"]\nform = \"setting\"\ntext = \
         \"fixture-model\"\n\n",
        "",
    );
    run_git(d.path(), &["commit", "-qam", "the model row taken out"]);
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    (d, parent, linked)
}

// Mutation: a record shared by the two trees, in the common git directory, is taken by the first
// write to hold no key any more, so the second tree's write leaves its own key where it was, which
// fails the last assertion.
#[test]
fn a_key_the_rows_stop_giving_is_taken_out_of_the_tree_that_writes_and_no_other() {
    for main_first in [true, false] {
        let (main, _parent, linked) = both_written_then_the_row_goes();
        let (first, second) = if main_first {
            (main.path(), linked.as_path())
        } else {
            (linked.as_path(), main.path())
        };
        written(first);
        assert!(
            local(first).get("fixtureModel").is_none(),
            "the tree that wrote drops the key: main first {main_first}"
        );
        assert_eq!(
            local(second)["fixtureModel"],
            "fixture-model",
            "the other tree's file is as it was: main first {main_first}"
        );
        written(second);
        assert!(
            local(second).get("fixtureModel").is_none(),
            "the other tree drops it at its own write: main first {main_first}"
        );
    }
}

// Mutation: two trees sharing one record fails the first assertion, a write in the worktree
// narrowing the main tree's; one that writes the main tree's record from the worktree fails the
// second.
#[test]
fn two_trees_keep_two_records() {
    let (main, _parent, linked) = main_and_linked();
    let common = local_record(main.path());
    let before = std::fs::read(&common).unwrap();
    written(&linked);
    assert_eq!(
        std::fs::read(&common).unwrap(),
        before,
        "a write in one tree changes not the other's"
    );
    assert_ne!(
        local_record(&linked),
        common,
        "the worktree's record is its own"
    );
    assert!(local_record(&linked).is_file());
}
