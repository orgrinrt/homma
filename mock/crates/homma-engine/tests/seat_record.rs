//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A binding record that does not read is refused by its path and the line
//! and column of the first fault, and none of its text is printed.

mod support;

use support::seats::{put, record, record_path, seat, text};
use support::start::at;
use support::steps::{marks, with_own};
use support::surface::{over, present};

/// The fields of the composed seat a record of an earlier form lacks: the record's own rule is to
/// refuse such a record, never to read a missing field as none.
const FIELDS: [&str; 6] = ["plan", "reads", "pushes", "prompt_fields", "repository_rows", "calls"];

#[test]
fn a_record_lacking_a_field_of_the_composed_seat_is_refused_as_one_of_an_earlier_build() {
    for field in FIELDS {
        let d = with_own(&[marks("a", "")]);
        assert_eq!(at(d.path(), "startup").status.code(), Some(0), "{field}");
        let text_of = record(d.path()).expect("a start bound the seat");
        let mut table: toml::Table = toml::from_str(&text_of).unwrap();
        let composed = table
            .get_mut("composed")
            .and_then(toml::Value::as_table_mut)
            .unwrap();
        assert!(
            composed.remove(field).is_some(),
            "the record a bind writes holds `{field}`, empty or not: {text_of}"
        );
        put(
            d.path(),
            ".git/homma/seat.toml",
            &toml::to_string(&table).unwrap(),
        );
        let out = seat(d.path(), None, &["may-dispatch", "building"]);
        let said = text(&out);
        assert!(!out.status.success(), "{field}: {said}");
        assert!(
            said.contains("does not read") && said.contains("a start that binds writes it again"),
            "{field}: the record is refused as one that does not read: {said}"
        );
    }
}

/// A word the record's text holds and no refusal may print.
const SENTINEL: &str = "sentinel-held-in-the-record";

#[test]
fn a_record_that_does_not_read_is_refused_by_place_and_prints_none_of_its_text() {
    let d = present();
    let path = record_path(d.path());
    let rel = path.strip_prefix(d.path()).unwrap().to_str().unwrap();
    for broken in [
        format!("role = \"builder\"\nseat = \"{SENTINEL}\"\nnot a line of toml {SENTINEL}\n"),
        format!("role = \"builder\"\nseat = \"x\"\n{SENTINEL} = \"{SENTINEL}\"\n"),
    ] {
        put(d.path(), rel, &broken);
        for out in [seat(d.path(), None, &["may-dispatch", "building"]), over(d.path(), &["write"])]
        {
            let said = text(&out);
            assert!(!out.status.success(), "{said}");
            assert!(!said.contains(SENTINEL), "{said}");
            assert!(said.contains("seat.toml:3:"), "{said}");
        }
    }
}
