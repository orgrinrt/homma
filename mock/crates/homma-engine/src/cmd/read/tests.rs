//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::cell::RefCell;

use homma_api::SummaryConfig;

use super::made::{ABSTRACT_BYTES, Maker, held_to_form, key_of, parted, places_of};
use super::store::{Kept, first_of};
use crate::cmd::summary::{Budget, OneShot, version_of};

// Mutation that fails it: the last line looked for anywhere in the answer, or the bound left out.
#[test]
fn an_abstract_names_places_and_ends_by_what_it_holds() {
    let good = "A list.\n- line 1: the first\nHolds: part";
    assert_eq!(held_to_form(&format!("\n{good}\n\n")), Ok(good.to_string()));
    assert_eq!(parted(good), ("A list.\n- line 1: the first", false));
    assert_eq!(
        parted("A list.\n- line 1: the first\n\nHolds: whole"),
        ("A list.\n- line 1: the first", true)
    );
    for bad in [
        "",
        "A list.\nHolds: part",
        "A list.\n- line 1: the first",
        "Holds: part\n- line 1: the first",
        "- line 1: the first\nHolds: partly",
    ] {
        assert!(held_to_form(bad).is_err(), "{bad:?}");
    }
    let sized = |bytes: usize| {
        let ends = "- line 1: \nHolds: part";
        held_to_form(&ends.replacen(
            ": \n",
            &format!(": {}\n", "x".repeat(bytes - ends.len())),
            1,
        ))
    };
    assert_eq!(
        sized(ABSTRACT_BYTES).map(|text| text.len()),
        Ok(ABSTRACT_BYTES)
    );
    assert!(sized(ABSTRACT_BYTES + 1).is_err());
}

/// A model that says of a text the number of its first line, and of a summary its first place.
#[derive(Default)]
struct Reader(RefCell<Vec<(bool, String)>>);

impl OneShot for &Reader {
    fn ask(&self, system: &str, content: &str) -> Result<String, String> {
        let abstracts = system.contains("Holds: whole");
        self.0.borrow_mut().push((abstracts, content.to_string()));
        let first = content.lines().next().unwrap_or_default();
        Ok(if abstracts {
            format!("A list.\n{first}\nHolds: part")
        } else {
            format!(
                "- line {}: a part",
                first.split('\t').next().unwrap_or_default()
            )
        })
    }
}

// Mutation that fails it: a text of two parts abstracted from its first, or its summary handed on with
// the headings of its parts, whose lines are read as places.
#[test]
fn a_text_too_long_for_one_call_is_abstracted_from_its_summary_by_the_file_s_own_lines() {
    let bytes = Budget::DEFAULT.part_bytes(0) + 1000;
    let text = "a line of the file\n".repeat(bytes / 19);
    let reader = Reader::default();
    let made = Maker::with(Some(&reader), SummaryConfig::default(), None)
        .abstract_of(&text)
        .unwrap();
    let calls = reader.0.borrow();
    let kinds: Vec<bool> = calls.iter().map(|(abstracts, _)| *abstracts).collect();
    assert_eq!(kinds, [false, false, true]);
    let places: Vec<&str> = calls[2].1.lines().collect();
    assert_eq!(places.len(), 2, "{places:?}");
    let second: usize = places[1]
        .strip_prefix("- line ")
        .and_then(|rest| rest.split(':').next())
        .and_then(|n| n.parse().ok())
        .unwrap();
    assert!(second > 1 && second <= text.lines().count(), "{second}");
    assert_eq!(made.text, "A list.\n- line 1: a part\nHolds: part");
}

// Mutation that fails it: the bytes, the rules or the model left out of the key, under which what was
// made of another is printed.
#[test]
fn other_bytes_other_rules_and_another_model_are_each_another_key() {
    let named = |model: &str| {
        SummaryConfig {
            model: model.to_string(),
            ..SummaryConfig::default()
        }
    };
    let key = key_of("text", "rules", &named("one"));
    assert_eq!(key, key_of("text", "rules", &named("one")));
    assert_ne!(key, key_of("other", "rules", &named("one")));
    assert_ne!(key, key_of("text", "others", &named("one")));
    assert_ne!(key, key_of("text", "rules", &named("two")));
}

// Mutation that fails it: an entry taken by its name alone.
#[test]
fn an_entry_whose_text_is_not_of_its_digest_is_passed_over() {
    let dir = tempfile::tempdir().unwrap();
    let entry = Kept {
        kind: "abstract",
        key:  "k".to_string(),
    };
    let put = |digest: &str, text: &str| {
        std::fs::write(dir.path().join(format!("abstract-k-{digest}.md")), text).unwrap();
    };
    put("0", "half");
    assert_eq!(first_of(dir.path(), &entry), None);
    let (one, two) = ("one", "two");
    put(&version_of(&[one]), one);
    put(&version_of(&[two]), two);
    let first = if version_of(&[one]) < version_of(&[two]) { one } else { two };
    assert_eq!(
        first_of(dir.path(), &entry)
            .map(|(_, text)| text)
            .as_deref(),
        Some(first)
    );
}

/// A model whose summaries are what it holds, and which counts what it is asked for an abstract of.
struct Says(&'static str, RefCell<Vec<String>>);

impl OneShot for &Says {
    fn ask(&self, system: &str, content: &str) -> Result<String, String> {
        if !system.contains("Holds: whole") {
            return Ok(self.0.to_string());
        }
        self.1.borrow_mut().push(content.to_string());
        Ok("A list.\n- line 1: a part\nHolds: part".to_string())
    }
}

// Mutation that fails it: an indented line of a summary dropped, after which an abstract is asked for of
// nothing and printed as the file's.
#[test]
fn an_abstract_is_never_made_of_no_place() {
    let text = "a line of the file\n".repeat((Budget::DEFAULT.part_bytes(0) + 1000) / 19);
    let of =
        |says: &Says| Maker::with(Some(says), SummaryConfig::default(), None).abstract_of(&text);
    let indented = Says("Summary:\n  - line 1: indented", RefCell::default());
    assert!(of(&indented).is_ok());
    assert_eq!(indented.1.take(), [
        "- line 1: indented\n- line 1: indented\n"
    ]);
}

// Mutation that fails it: an abstract asked for of nothing, or of more than one call takes.
#[test]
fn a_summary_with_no_place_and_one_over_a_call_have_no_places_to_hand_on() {
    assert_eq!(
        places_of("part 1 of 2, lines 1-9\n  - line 1: a\n\n1 summary line(s) above"),
        Ok("- line 1: a\n".to_string())
    );
    assert!(
        places_of("part 1 of 2, lines 1-9\nnothing")
            .unwrap_err()
            .contains("no line of a place")
    );
    let room = Budget::DEFAULT.part_bytes(0);
    let long = "- line 1: a part of it\n".repeat(room / 23 + 1);
    assert!(
        places_of(&long)
            .unwrap_err()
            .contains("does not fit one call")
    );
}
