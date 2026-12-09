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
    assert_eq!(registered(d.path(), "Notification"), [mine.clone()]);
    let out = seat(d.path(), None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    written(d.path());
    assert_eq!(registered(d.path(), "Notification"), [mine.clone()]);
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
