//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The surface's kinds in homma's layer, `surface_key` and `surface_value`,
//! with the class's `values` and `lists` and the seat's `answers`, and every
//! form of a row read into its types or refused by the checks that span its
//! fields, each refusal naming the row's file and line and no value.

use std::fs;
use std::path::Path;

use homma_api::surface_keys::{ByHand, Form, KeyPlace, Miss, Reachable};
use homma_org::seats::{self, Content, Rows};
use homma_org::surface_keys::SurfaceValue;

const SENTINEL: &str = "SENTINEL_surface_text";

const CLASSES: &str = "\
[[seat_class]]
id = \"coordinator\"
description = \"Runs the helpers.\"
values = [\"effort_high\"]
lists = [\"coordinating\"]

[[seat_class]]
id = \"reviewer\"
description = \"Reads a diff.\"
values = [\"effort_low\"]
";

const SEATS: &str = "\
[[seat]]
id = \"coord\"
description = \"The coordinator's seat.\"
classes = [\"coordinator\", \"reviewer\"]
answers = [\"effort_high\"]
";

/// Write `text` at `rel` under `root`, making its directories.
fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A `surface_key` row `probe` of `form` with `rest` after it.
fn key_row(form: &str, rest: &str) -> String {
    format!("[[surface_key]]\nid = \"probe\"\nkey = [\"probe\"]\nform = \"{form}\"\n{rest}")
}

/// The rows, or the refusal lines, of a load of `keys` as
/// `registry/keys.toml` beside a key `effort` and its two values.
fn load(keys: &str) -> Result<Rows, Vec<String>> {
    let d = tempfile::tempdir().unwrap();
    put(
        d.path(),
        "registry/effort.toml",
        "[[surface_key]]\nid = \"effort\"\nkey = [\"effortLevel\"]\nform = \"setting\"\n\n\
         [[surface_value]]\nid = \"effort_high\"\nkey = \"effort\"\nnumber = 3\n\n\
         [[surface_value]]\nid = \"effort_low\"\nkey = \"effort\"\nnumber = 1\n",
    );
    put(d.path(), "registry/keys.toml", keys);
    seats::load(&Content::new(d.path(), Vec::new()))
        .map_err(|refused| refused.iter().map(|r| r.line().to_string()).collect())
}

/// The one refusal of `keys`, which names the row and its place and carries
/// no value.
fn refused_once(keys: &str) -> String {
    let lines = load(keys).expect_err("refused");
    assert_eq!(lines.len(), 1, "{keys}\n{lines:?}");
    let line = lines[0].clone();
    assert!(line.contains("`probe`"), "the row is named: {line}");
    assert!(
        line.contains("registry/keys.toml:1"),
        "the row's file and line are named: {line}"
    );
    assert!(!line.contains(SENTINEL), "a value was printed: {line}");
    line
}

/// The `probe` key row's value as read.
fn read_value(rest: &str) -> Option<SurfaceValue> {
    let rows = load(&key_row("setting", rest)).unwrap();
    rows.keys()["probe"].value().cloned()
}

/// Every value field of a row, each with a value of its type.
const VALUE_FIELDS: [(&str, &str); 7] = [
    ("text", "text = \"SENTINEL_surface_text\""),
    ("number", "number = 7"),
    ("flag", "flag = true"),
    ("items", "items = [\"SENTINEL_surface_text\"]"),
    ("absent", "absent = true"),
    ("produced", "produced = true"),
    ("secret", "secret = true"),
];

#[test]
fn homma_s_layer_declares_the_surface_s_kinds_and_their_fields_on_a_class_and_a_seat() {
    let kinds = seats::kinds().unwrap();
    let fields = |kind: &str| -> Vec<String> {
        let k = kinds
            .get(kind)
            .unwrap_or_else(|| panic!("`{kind}` is declared"));
        let mut f: Vec<String> = k.fields.iter().map(|f| f.name.clone()).collect();
        f.sort();
        f
    };
    assert_eq!(fields("surface_key"), [
        "absent",
        "by_hand",
        "flag",
        "form",
        "item_field",
        "items",
        "key",
        "miss",
        "number",
        "own",
        "produced",
        "reason",
        "secret",
        "seen_in",
        "seen_read",
        "text",
    ]);
    assert_eq!(fields("surface_value"), [
        "absent",
        "flag",
        "item_field",
        "items",
        "key",
        "number",
        "text",
    ]);
    assert!(fields("seat_class").contains(&"values".to_string()));
    assert!(fields("seat_class").contains(&"lists".to_string()));
    assert!(fields("seat").contains(&"answers".to_string()));
}

#[test]
fn each_value_field_of_a_key_row_is_read_into_its_value_and_none_is_no_value() {
    assert_eq!(read_value(""), None);
    assert_eq!(
        read_value("text = \"plain\""),
        Some(SurfaceValue::Text("plain".into()))
    );
    assert_eq!(read_value("number = 7"), Some(SurfaceValue::Number(7)));
    assert_eq!(read_value("flag = false"), Some(SurfaceValue::Flag(false)));
    assert_eq!(
        read_value("items = [\"a\", \"b\"]"),
        Some(SurfaceValue::Items {
            items:      vec!["a".into(), "b".into()],
            item_field: None,
        })
    );
    assert_eq!(
        read_value("items = [\"a\"]\nitem_field = \"serverName\""),
        Some(SurfaceValue::Items {
            items:      vec!["a".into()],
            item_field: Some("serverName".into()),
        })
    );
    assert_eq!(read_value("absent = true"), Some(SurfaceValue::Absent));
    assert_eq!(read_value("produced = true"), Some(SurfaceValue::Produced));
    let rows = load(&key_row(
        "variable",
        "secret = true\nby_hand = [\"env_dialog\"]\nmiss = \"stop\"\n",
    ))
    .unwrap();
    assert_eq!(rows.keys()["probe"].value(), Some(&SurfaceValue::Secret));
}

#[test]
fn a_key_row_reads_its_levels_its_form_its_places_and_its_miss() {
    let rows = load(
        "[[surface_key]]\nid = \"probe\"\nkey = [\"enabledPlugins\", \"a.b@c\"]\nform = \
         \"setting\"\nnumber = 1\nby_hand = [\"setup_env\"]\nseen_read = [\"setup_env\"]\nmiss = \
         \"report\"\nown = true\nreason = \"Why.\"\n",
    )
    .unwrap();
    let row = &rows.keys()["probe"];
    assert_eq!(row.key().as_slice(), ["enabledPlugins", "a.b@c"]);
    assert_eq!(row.form(), Form::Setting);
    assert_eq!(row.by_hand(), [ByHand::SetupEnv]);
    assert_eq!(row.seen_read(), [KeyPlace::ByHand(ByHand::SetupEnv)]);
    assert_eq!(row.miss(), Some(Miss::Report));
    assert!(row.own());

    let rows = load(&key_row(
        "variable",
        "text = \"x\"\nby_hand = [\"env_dialog\", \"setup_env\"]\nmiss = \"stop\"\n",
    ))
    .unwrap();
    let row = &rows.keys()["probe"];
    assert_eq!(row.form(), Form::Variable);
    assert_eq!(row.miss(), Some(Miss::Stop(ByHand::EnvDialog)));
    assert!(!row.own());

    for (form, read) in [
        ("setting", Form::Setting),
        ("variable", Form::Variable),
        ("account", Form::Account),
    ] {
        let rows = load(&key_row(form, "")).unwrap();
        assert_eq!(rows.keys()["probe"].form(), read);
    }
}

#[test]
fn the_places_a_key_lies_in_are_its_by_hand_places_or_else_those_its_form_reaches() {
    let places = |form: &str, rest: &str| -> Vec<KeyPlace> {
        load(&key_row(form, rest)).unwrap().keys()["probe"].places()
    };
    let reached = Reachable::ALL.map(KeyPlace::Reachable).to_vec();
    assert_eq!(places("setting", ""), reached);
    assert_eq!(places("variable", ""), reached);
    assert_eq!(places("account", ""), [KeyPlace::ByHand(ByHand::Account)]);
    assert_eq!(places("variable", "by_hand = [\"env_dialog\"]\n"), [
        KeyPlace::ByHand(ByHand::EnvDialog)
    ]);
    assert_eq!(places("account", "by_hand = [\"account\"]\n"), [
        KeyPlace::ByHand(ByHand::Account)
    ]);
}

#[test]
fn a_key_row_holding_two_value_fields_is_refused_naming_both_for_every_pair() {
    for (i, (a, a_row)) in VALUE_FIELDS.iter().enumerate() {
        for (b, b_row) in &VALUE_FIELDS[i + 1 ..] {
            let line = refused_once(&key_row(
                "setting",
                &format!("{a_row}\n{b_row}\nby_hand = [\"env_dialog\"]\n"),
            ));
            assert!(
                line.contains(&format!("`{a}`")) && line.contains(&format!("`{b}`")),
                "`{a}` and `{b}`: {line}"
            );
        }
    }
}

#[test]
fn item_field_with_no_items_is_refused_and_beside_items_is_read() {
    let line = refused_once(&key_row("setting", "item_field = \"serverName\"\n"));
    assert!(
        line.contains("`item_field`") && line.contains("`items`"),
        "{line}"
    );
    assert!(
        load(&key_row(
            "setting",
            "items = [\"a\"]\nitem_field = \"serverName\"\n"
        ))
        .is_ok()
    );
}

#[test]
fn a_flag_on_a_variable_is_refused_and_a_number_or_a_text_is_read() {
    let line = refused_once(&key_row("variable", "flag = true\n"));
    assert!(
        line.contains("`flag`") && line.contains("variable"),
        "{line}"
    );
    assert!(load(&key_row("variable", "number = 1\n")).is_ok());
    assert!(load(&key_row("variable", "text = \"1\"\n")).is_ok());
    assert!(load(&key_row("setting", "flag = true\n")).is_ok());
}

#[test]
fn a_stop_with_no_by_hand_place_is_refused_and_one_with_a_place_is_read() {
    let line = refused_once(&key_row("variable", "text = \"x\"\nmiss = \"stop\"\n"));
    assert!(
        line.contains("`stop`") && line.contains("`by_hand`"),
        "{line}"
    );
    for place in ByHand::ALL {
        let rows = load(&key_row(
            "variable",
            &format!("by_hand = [\"{}\"]\nmiss = \"stop\"\n", place.as_str()),
        ))
        .unwrap();
        assert_eq!(rows.keys()["probe"].miss(), Some(Miss::Stop(place)));
    }
}

#[test]
fn a_seen_read_place_the_key_does_not_lie_in_is_refused_naming_it() {
    let line = refused_once(&key_row(
        "variable",
        "by_hand = [\"env_dialog\"]\nseen_read = [\"user_settings\"]\n",
    ));
    assert!(
        line.contains("`user_settings`") && line.contains("`seen_read`"),
        "{line}"
    );
    let line = refused_once(&key_row("setting", "seen_read = [\"account\"]\n"));
    assert!(line.contains("`account`"), "{line}");
    assert!(
        load(&key_row(
            "setting",
            "seen_read = [\"user_settings\", \"project_settings\"]\n"
        ))
        .is_ok()
    );
}

#[test]
fn a_secret_with_a_value_field_or_a_place_the_generator_reaches_is_refused() {
    for (field, row) in VALUE_FIELDS.iter().filter(|(f, _)| *f != "secret") {
        let line = refused_once(&key_row(
            "variable",
            &format!("secret = true\n{row}\nby_hand = [\"env_dialog\"]\n"),
        ));
        assert!(
            line.contains("`secret`") && line.contains(&format!("`{field}`")),
            "{line}"
        );
    }
    let line = refused_once(&key_row("variable", "secret = true\n"));
    assert!(
        line.contains("`secret`") && line.contains("`user_settings`"),
        "{line}"
    );
    assert!(
        load(&key_row(
            "variable",
            "secret = true\nby_hand = [\"env_dialog\"]\n"
        ))
        .is_ok()
    );
}

#[test]
fn a_value_s_debug_prints_the_word_of_its_field_and_never_a_text() {
    let shown = [SurfaceValue::Text(SENTINEL.into()), SurfaceValue::Items {
        items:      vec![SENTINEL.into()],
        item_field: Some(SENTINEL.into()),
    }];
    for v in shown {
        let printed = format!("{v:?} {v:#?}");
        assert!(!printed.contains(SENTINEL), "{printed}");
    }
    assert!(format!("{:?}", SurfaceValue::Text(SENTINEL.into())).contains("text"));
    assert!(format!("{:?}", SurfaceValue::Number(7)).contains('7'));
}

#[test]
fn a_surface_value_is_read_with_its_key_and_its_one_value() {
    let rows = load("").unwrap();
    let high = &rows.values()["effort_high"];
    assert_eq!(high.key().as_str(), "effort");
    assert_eq!(high.value(), &SurfaceValue::Number(3));
    assert_eq!(high.place().file(), "registry/effort.toml");
    for (field, row, value) in [
        (
            "text",
            "text = \"plain\"",
            SurfaceValue::Text("plain".into()),
        ),
        ("flag", "flag = true", SurfaceValue::Flag(true)),
        (
            "items",
            "items = [\"a\"]\nitem_field = \"f\"",
            SurfaceValue::Items {
                items:      vec!["a".into()],
                item_field: Some("f".into()),
            },
        ),
        ("absent", "absent = true", SurfaceValue::Absent),
    ] {
        let rows = load(&format!(
            "{}\n[[surface_value]]\nid = \"v\"\nkey = \"probe\"\n{row}\n",
            key_row("setting", "")
        ))
        .unwrap_or_else(|l| panic!("`{field}`: {l:?}"));
        assert_eq!(rows.values()["v"].value(), &value, "`{field}`");
    }
}

#[test]
fn a_surface_value_with_no_value_two_or_item_field_alone_is_refused() {
    let with = |rest: &str| {
        format!(
            "[[surface_value]]\nid = \"probe\"\nkey = \"effort\"\n{rest}\n{}",
            key_row("setting", "")
        )
    };
    for (rest, named) in [
        ("", "no value"),
        ("number = 1\ntext = \"SENTINEL_surface_text\"", "`text`"),
        ("item_field = \"f\"", "`item_field`"),
    ] {
        let line = refused_once(&with(rest));
        assert!(line.contains(named), "{rest}: {line}");
    }
}

#[test]
fn a_surface_value_flag_at_a_variable_is_refused_as_its_key_row_is() {
    let line = refused_once(&format!(
        "[[surface_value]]\nid = \"probe\"\nkey = \"var\"\nflag = true\n\n[[surface_key]]\nid = \
         \"var\"\nkey = [\"VAR\"]\nform = \"variable\"\n"
    ));
    assert!(
        line.contains("`flag`") && line.contains("variable"),
        "{line}"
    );
}

#[test]
fn a_surface_value_holding_produced_or_secret_is_refused_by_name() {
    for field in ["produced", "secret"] {
        let keys = format!(
            "[[surface_value]]\nid = \"probe\"\nkey = \"effort\"\n{field} = true\n{}",
            key_row("setting", "")
        );
        let lines = load(&keys).expect_err("refused");
        assert_eq!(lines.len(), 1, "{field}: {lines:?}");
        let line = &lines[0];
        for named in ["`surface_value::probe`", &format!("`{field}`"), "registry/keys.toml:1"] {
            assert!(line.contains(named), "{field}: {named} in {line}");
        }
    }
}

#[test]
fn a_class_reads_its_values_and_lists_and_a_seat_its_answers() {
    let d = tempfile::tempdir().unwrap();
    put(
        d.path(),
        "registry/effort.toml",
        "[[surface_key]]\nid = \"effort\"\nkey = [\"effortLevel\"]\nform = \"setting\"\n\n\
         [[surface_value]]\nid = \"effort_high\"\nkey = \"effort\"\nnumber = 3\n\n\
         [[surface_value]]\nid = \"effort_low\"\nkey = \"effort\"\nnumber = 1\n",
    );
    put(d.path(), "registry/classes.toml", CLASSES);
    put(d.path(), "registry/seats.toml", SEATS);
    put(
        d.path(),
        "lists/coordinating.json",
        r#"{ "permissions": { "allow": ["Read"] } }"#,
    );
    let lists = [(
        "coordinating".to_string(),
        "lists/coordinating.json".to_string(),
    )];
    let rows = seats::load(&Content::new(d.path(), Vec::new()).lists(lists.into())).unwrap();
    assert_eq!(rows.classes()["coordinator"].values, ["effort_high"]);
    assert_eq!(rows.classes()["coordinator"].lists, ["coordinating"]);
    assert!(rows.classes()["reviewer"].lists.is_empty());
    assert_eq!(rows.seats()["coord"].answers, ["effort_high"]);
}

/// A `surface_key` row `probe` of `form` at the key `key`, as the row spells
/// it, or with no `key` where it is none.
fn row_at(form: &str, key: Option<&str>) -> String {
    let key = key.map(|k| format!("key = {k}\n")).unwrap_or_default();
    format!("[[surface_key]]\nid = \"probe\"\n{key}form = \"{form}\"\nnumber = 1\n")
}

#[test]
fn a_key_row_with_an_empty_or_missing_key_is_refused_naming_the_field() {
    for form in ["setting", "variable", "account"] {
        for key in [None, Some("[]")] {
            let lines = load(&row_at(form, key)).expect_err(form);
            assert!(
                lines
                    .iter()
                    .any(|l| l.contains("probe`") && l.contains("`key`")),
                "{form} {key:?}: {lines:?}"
            );
        }
    }
}

#[test]
fn a_variable_of_more_than_one_level_is_refused_and_of_one_is_read() {
    let line = refused_once(&row_at("variable", Some("[\"A\", \"B\"]")));
    assert!(
        line.contains("`key`") && line.contains("variable"),
        "{line}"
    );
    assert!(load(&row_at("variable", Some("[\"A\"]"))).is_ok());
    assert!(load(&row_at("setting", Some("[\"a\", \"b\"]"))).is_ok());
    assert!(load(&row_at("account", Some("[\"a\", \"b\"]"))).is_ok());
}

#[test]
fn a_form_a_miss_or_a_place_outside_its_words_is_refused() {
    for rest in [
        ("form", key_row("settings", "")),
        ("miss", key_row("setting", "miss = \"halt\"\n")),
        (
            "by_hand",
            key_row("setting", "by_hand = [\"user_settings\"]\n"),
        ),
        (
            "seen_read",
            key_row("setting", "seen_read = [\"anywhere\"]\n"),
        ),
    ] {
        let lines = load(&rest.1).expect_err(rest.0);
        assert!(
            lines.iter().any(|l| l.contains(&format!("`{}`", rest.0))),
            "`{}`: {lines:?}",
            rest.0
        );
    }
}
