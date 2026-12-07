//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The guarded lists `[surface] lists` names: each spelling of a guarded
//! key's items read, every other spelling refused by the file and the key's
//! levels and never by an item, and the lists read with the rows.

use std::collections::BTreeMap;
use std::path::Path;

use homma_org::seats::{self, Content};
use homma_org::surface_keys::{GuardedList, ListItem, ListShape};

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
            "servers": ["notes"],
            "plugins": { "on@m": true, "off@m": false },
            "outer": { "inner": ["x"] }
        }"#,
    )
    .unwrap();
    let shapes: Vec<(Vec<String>, ListShape)> =
        list.shapes().iter().map(|(k, s)| (k.clone(), *s)).collect();
    assert_eq!(shapes, [
        (vec!["outer".into(), "inner".into()], ListShape::Items),
        (vec!["permissions".into()], ListShape::Sides),
        (vec!["plugins".into()], ListShape::Switches),
        (vec!["servers".into()], ListShape::Items),
    ]);
    let mut allow = list.allow().to_vec();
    allow.sort();
    assert_eq!(allow, [
        item(&["outer", "inner"], "x"),
        item(&["permissions"], "Read"),
        item(&["plugins"], "on@m"),
        item(&["servers"], "notes"),
    ]);
    let mut deny = list.deny().to_vec();
    deny.sort();
    assert_eq!(deny, [
        item(&["permissions"], "Edit"),
        item(&["plugins"], "off@m")
    ]);
}

#[test]
fn a_key_spelled_no_way_a_list_spells_it_is_refused_by_its_levels_and_no_item() {
    for (text, levels) in [
        (r#"{ "a": { "b": "SENTINEL_item" } }"#, "a.b"),
        (r#"{ "a": [1, "SENTINEL_item"] }"#, "a"),
        (r#"{ "a": { "allow": "SENTINEL_item" } }"#, "a"),
        (r#"{ "a": {} }"#, "a"),
        (r#"{ "a": 3 }"#, "a"),
    ] {
        let line = GuardedList::read("lists/a.json", text).expect_err(text);
        assert!(line.contains("lists/a.json"), "{line}");
        assert!(line.contains(&format!("`{levels}`")), "{line}");
        assert!(!line.contains("SENTINEL"), "{line}");
    }
}

#[test]
fn a_list_that_does_not_parse_or_is_no_object_is_refused_by_its_place() {
    let line = GuardedList::read("lists/a.json", "{\n  \"a\": [\"SENTINEL_item\",\n").unwrap_err();
    assert!(line.starts_with("lists/a.json:"), "{line}");
    assert!(!line.contains("SENTINEL"), "{line}");
    let line = GuardedList::read("lists/a.json", r#"["SENTINEL_item"]"#).unwrap_err();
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
            ("lists/first.json", r#"{ "servers": ["a"] }"#),
            ("lists/second.json", r#"{ "servers": ["b"] }"#),
        ],
        &[("first", "lists/first.json"), ("second", "lists/second.json")],
    )
    .unwrap();
    assert_eq!(rows.lists().keys().collect::<Vec<_>>(), ["first", "second"]);
    assert_eq!(rows.lists()["second"].allow(), [item(&["servers"], "b")]);
}

#[test]
fn a_class_naming_a_list_no_table_names_is_refused_by_name() {
    let lines = load(&[("lists/first.json", r#"{ "servers": ["a"] }"#)], &[(
        "first",
        "lists/first.json",
    )])
    .unwrap_err();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains("`two`") && lines[0].contains("`second`"),
        "{lines:?}"
    );
}

#[test]
fn a_list_file_that_is_not_there_is_refused_by_name() {
    let lines = load(&[("lists/first.json", r#"{ "servers": ["a"] }"#)], &[
        ("first", "lists/first.json"),
        ("second", "lists/gone.json"),
    ])
    .unwrap_err();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains("`second`") && lines[0].contains("lists/gone.json"),
        "{lines:?}"
    );
}

#[test]
fn a_key_two_lists_spell_two_ways_is_refused_naming_both() {
    let lines = load(
        &[
            ("lists/first.json", r#"{ "servers": ["SENTINEL_a"] }"#),
            (
                "lists/second.json",
                r#"{ "servers": { "SENTINEL_b": true } }"#,
            ),
        ],
        &[("first", "lists/first.json"), ("second", "lists/second.json")],
    )
    .unwrap_err();
    assert_eq!(lines.len(), 1, "{lines:?}");
    for w in ["`first`", "`second`", "`servers`"] {
        assert!(lines[0].contains(w), "{w} in {lines:?}");
    }
    assert!(!lines[0].contains("SENTINEL"), "{lines:?}");
}
