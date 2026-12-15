//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The guarded lists `[surface] lists` names: each spelling of a guarded
//! key's items read, every other spelling refused by the file and the key's
//! levels and never by an item, and the lists read with the rows.

use std::collections::BTreeMap;
use std::path::Path;

use homma_api::SurfaceConfig;
use homma_org::seats::{self, Content};
use homma_org::surface_keys::{Guarded, GuardedList, ListItem, ListShape};

fn item(key: &[&str], item: &str) -> ListItem {
    ListItem {
        key:  key.iter().map(|l| (*l).to_string()).collect(),
        item: item.to_string(),
    }
}

#[test]
fn each_spelling_of_a_key_s_items_is_read_with_its_shape() {
    let list = GuardedList::read(
        "lists/a.json",
        r#"{
            "permissions": { "allow": ["Read"], "deny": ["Edit"] },
            "allowedMcpServers": ["notes"],
            "enabledPlugins": { "on@m": true, "off@m": false },
            "sandbox": { "inner": ["x"] }
        }"#,
        Guarded::shipped(),
    )
    .unwrap();
    let shapes: Vec<(Vec<String>, ListShape)> =
        list.shapes().iter().map(|(k, s)| (k.clone(), *s)).collect();
    assert_eq!(shapes, [
        (vec!["allowedMcpServers".into()], ListShape::Items),
        (vec!["enabledPlugins".into()], ListShape::Switches),
        (vec!["permissions".into()], ListShape::Sides),
        (vec!["sandbox".into(), "inner".into()], ListShape::Items),
    ]);
    let mut allow = list.allow().to_vec();
    allow.sort();
    assert_eq!(allow, [
        item(&["allowedMcpServers"], "notes"),
        item(&["enabledPlugins"], "on@m"),
        item(&["permissions"], "Read"),
        item(&["sandbox", "inner"], "x"),
    ]);
    let mut deny = list.deny().to_vec();
    deny.sort();
    assert_eq!(deny, [
        item(&["enabledPlugins"], "off@m"),
        item(&["permissions"], "Edit"),
    ]);
}

#[test]
fn a_key_spelled_no_way_a_list_spells_it_is_refused_by_its_levels_and_no_item() {
    for (text, levels) in [
        (r#"{ "sandbox": { "b": "SENTINEL_item" } }"#, "sandbox.b"),
        (r#"{ "sandbox": [1, "SENTINEL_item"] }"#, "sandbox"),
        (r#"{ "sandbox": { "allow": "SENTINEL_item" } }"#, "sandbox"),
        (r#"{ "sandbox": {} }"#, "sandbox"),
        (r#"{ "sandbox": 3 }"#, "sandbox"),
    ] {
        let line = GuardedList::read("lists/a.json", text, Guarded::shipped()).expect_err(text);
        assert!(line.contains("lists/a.json"), "{line}");
        assert!(line.contains(&format!("`{levels}`")), "{line}");
        assert!(!line.contains("SENTINEL"), "{line}");
    }
}

#[test]
fn a_list_that_does_not_parse_or_is_no_object_is_refused_by_its_place() {
    let line = GuardedList::read(
        "lists/a.json",
        "{\n  \"a\": [\"SENTINEL_item\",\n",
        Guarded::shipped(),
    )
    .unwrap_err();
    assert!(line.starts_with("lists/a.json:"), "{line}");
    assert!(!line.contains("SENTINEL"), "{line}");
    let line =
        GuardedList::read("lists/a.json", r#"["SENTINEL_item"]"#, Guarded::shipped()).unwrap_err();
    assert!(line.contains("holds no JSON object"), "{line}");
    assert!(!line.contains("SENTINEL"), "{line}");
}

const CLASSES: &str = "\
[[seat_class]]
id = \"one\"
description = \"One.\"
lists = [\"first\"]

[[seat_class]]
id = \"two\"
description = \"Two.\"
lists = [\"second\"]
";

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The rows at a root holding `CLASSES` and the list files `files`, with
/// `[surface] lists` naming `named`.
fn load(files: &[(&str, &str)], named: &[(&str, &str)]) -> Result<seats::Rows, Vec<String>> {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/classes.toml", CLASSES);
    for (rel, text) in files {
        put(d.path(), rel, text);
    }
    let lists: BTreeMap<String, String> = named
        .iter()
        .map(|(n, f)| ((*n).to_string(), (*f).to_string()))
        .collect();
    seats::load(&Content::new(d.path(), Vec::new()).lists(lists))
        .map_err(|r| r.iter().map(|r| r.line().to_string()).collect())
}

#[test]
fn the_lists_are_read_with_the_rows_by_name() {
    let rows = load(
        &[
            ("lists/first.json", r#"{ "allowedMcpServers": ["a"] }"#),
            ("lists/second.json", r#"{ "allowedMcpServers": ["b"] }"#),
        ],
        &[("first", "lists/first.json"), ("second", "lists/second.json")],
    )
    .unwrap();
    assert_eq!(rows.lists().keys().collect::<Vec<_>>(), ["first", "second"]);
    assert_eq!(rows.lists()["second"].allow(), [item(
        &["allowedMcpServers"],
        "b"
    )]);
}

#[test]
fn a_class_naming_a_list_no_table_names_is_refused_by_name() {
    let lines = load(
        &[("lists/first.json", r#"{ "allowedMcpServers": ["a"] }"#)],
        &[("first", "lists/first.json")],
    )
    .unwrap_err();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains("`two`") && lines[0].contains("`second`"),
        "{lines:?}"
    );
}

#[test]
fn a_list_file_that_is_not_there_is_refused_by_name() {
    let lines = load(
        &[("lists/first.json", r#"{ "allowedMcpServers": ["a"] }"#)],
        &[("first", "lists/first.json"), ("second", "lists/gone.json")],
    )
    .unwrap_err();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains("`second`") && lines[0].contains("lists/gone.json"),
        "{lines:?}"
    );
}

#[test]
fn a_list_key_that_lies_under_no_guarded_entry_is_refused_by_the_file_and_its_levels() {
    for (text, levels) in [
        (r#"{ "env": { "SENTINEL_X": true } }"#, "env"),
        (r#"{ "myTool": ["SENTINEL_item"] }"#, "myTool"),
        (
            r#"{ "outer": { "inner": ["SENTINEL_item"] } }"#,
            "outer.inner",
        ),
        (
            r#"{ "permissions": { "allow": ["Read"] }, "theme": ["SENTINEL_item"] }"#,
            "theme",
        ),
        // A list holds settings keys, and a variable's entry guards a variable
        // by its name and no setting of that name.
        (r#"{ "HTTPS_PROXY": ["SENTINEL_item"] }"#, "HTTPS_PROXY"),
        (
            r#"{ "ANTHROPIC_API_KEY": { "a": true } }"#,
            "ANTHROPIC_API_KEY",
        ),
    ] {
        let lines = load(
            &[("lists/first.json", text), ("lists/second.json", "{}")],
            &[("first", "lists/first.json"), ("second", "lists/second.json")],
        )
        .expect_err(text);
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0].contains("lists/first.json"), "{lines:?}");
        assert!(lines[0].contains(&format!("`{levels}`")), "{lines:?}");
        assert!(lines[0].contains("no guarded entry"), "{lines:?}");
        assert!(!lines[0].contains("SENTINEL"), "{lines:?}");
    }
}

#[test]
fn a_list_key_under_an_entry_the_workspace_adds_is_read() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/classes.toml", CLASSES);
    put(
        d.path(),
        "lists/first.json",
        r#"{ "myTool": { "grants": ["a"] } }"#,
    );
    put(d.path(), "lists/second.json", "{}");
    let lists: BTreeMap<String, String> = [
        ("first".to_string(), "lists/first.json".to_string()),
        ("second".to_string(), "lists/second.json".to_string()),
    ]
    .into();
    let content = Content::new(d.path(), Vec::new()).lists(lists);
    assert!(seats::load(&content).is_err());
    let surface: SurfaceConfig = toml::from_str("guarded = [[\"myTool\"]]\n").unwrap();
    let added = Guarded::shipped().with_added(&surface.guarded);
    let rows = seats::load(&content.guarded(added)).unwrap();
    assert_eq!(rows.lists()["first"].allow(), [item(
        &["myTool", "grants"],
        "a"
    )]);
}

/// The rows at a root holding `CLASSES`, the list `first` holding `text` and
/// the list `second` empty, under homma's list with `added` after it.
fn load_under(text: &str, added: &str) -> Result<seats::Rows, Vec<String>> {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "lists/first.json", text);
    put(d.path(), "lists/second.json", "{}");
    let lists: BTreeMap<String, String> = [
        ("first".to_string(), "lists/first.json".to_string()),
        ("second".to_string(), "lists/second.json".to_string()),
    ]
    .into();
    let surface: SurfaceConfig = toml::from_str(added).unwrap();
    let guarded = Guarded::shipped().with_added(&surface.guarded);
    seats::load(
        &Content::new(d.path(), Vec::new())
            .lists(lists)
            .guarded(guarded),
    )
    .map_err(|r| r.iter().map(|r| r.line().to_string()).collect())
}

#[test]
fn a_list_key_named_like_a_guarded_variable_lies_under_none_and_an_added_entry_of_either_form_covers_one()
 {
    // The variable's entry of homma's list covers no list key of its name.
    let lines = load_under(r#"{ "HTTPS_PROXY": ["a"] }"#, "").unwrap_err();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("`HTTPS_PROXY`"), "{lines:?}");
    assert!(lines[0].contains("no guarded entry"), "{lines:?}");
    // An added entry naming a variable's one name covers the list key of it.
    let rows = load_under(
        r#"{ "HTTPS_PROXY": ["a"] }"#,
        "guarded = [[\"HTTPS_PROXY\"]]\n",
    )
    .unwrap();
    assert_eq!(rows.lists()["first"].allow(), [item(&["HTTPS_PROXY"], "a")]);
    // An added entry of a setting's levels covers a list key under it.
    let rows = load_under(
        r#"{ "myTool": { "grants": { "deeper": ["b"] } } }"#,
        "guarded = [[\"myTool\", \"grants\"]]\n",
    )
    .unwrap();
    assert_eq!(rows.lists()["first"].allow(), [item(
        &["myTool", "grants", "deeper"],
        "b"
    )]);
    // And beside it, nothing is covered.
    let lines = load_under(
        r#"{ "myTool": { "other": ["b"] } }"#,
        "guarded = [[\"myTool\", \"grants\"]]\n",
    )
    .unwrap_err();
    assert!(lines[0].contains("`myTool.other`"), "{lines:?}");
}

#[test]
fn a_key_two_lists_spell_two_ways_is_refused_naming_both() {
    let lines = load(
        &[
            (
                "lists/first.json",
                r#"{ "allowedMcpServers": ["SENTINEL_a"] }"#,
            ),
            (
                "lists/second.json",
                r#"{ "allowedMcpServers": { "SENTINEL_b": true } }"#,
            ),
        ],
        &[("first", "lists/first.json"), ("second", "lists/second.json")],
    )
    .unwrap_err();
    assert_eq!(lines.len(), 1, "{lines:?}");
    for w in ["`first`", "`second`", "`allowedMcpServers`"] {
        assert!(lines[0].contains(w), "{w} in {lines:?}");
    }
    assert!(!lines[0].contains("SENTINEL"), "{lines:?}");
}
