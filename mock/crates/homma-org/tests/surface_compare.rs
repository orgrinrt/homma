//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The comparer of a seat with a settings file: the permission lines and every list of a guarded
//! key that is a set compared as sets, every other array by position, a produced key only for
//! being there, each differing path given with how, a set's two counts, and no value.

use std::collections::BTreeMap;
use std::fs;

use homma_org::seats::{self, Content};
use homma_org::surface_keys::{Difference, How, Kinds, RecordedList, Step, compare};
use serde_json::json;

fn key(name: &str) -> Step {
    Step::Key(name.to_string())
}

fn paths(found: &[Difference]) -> Vec<(Vec<Step>, How)> {
    found.iter().map(|d| (d.path.clone(), d.how)).collect()
}

// Fails if a set is compared by position, or its counts count a repeated item twice.
#[test]
fn the_permission_lines_are_compared_as_sets_and_the_two_counts_are_given() {
    let seat = json!({"permissions": {"allow": ["a", "b", "c"], "deny": ["x", "y"]}});
    let same = json!({"permissions": {"allow": ["c", "b", "a", "a"], "deny": ["y", "x"]}});
    assert_eq!(compare(&seat, &same, &Kinds::permissions()), []);
    let file = json!({"permissions": {"allow": ["b", "c", "d", "d", "e"], "deny": ["x", "y"]}});
    assert_eq!(paths(&compare(&seat, &file, &Kinds::permissions())), [(
        vec![key("permissions"), key("allow")],
        How::Set {
            seat: 1,
            file: 2,
        }
    )]);
}

// Fails if an array that is no set is compared as one, or a place beyond the shorter is not given.
#[test]
fn every_other_array_is_compared_by_position() {
    let seat = json!({"list": [1, 2, 3]});
    let file = json!({"list": [2, 1]});
    assert_eq!(paths(&compare(&seat, &file, &Kinds::permissions())), [
        (vec![key("list"), Step::At(0)], How::Differs),
        (vec![key("list"), Step::At(1)], How::Differs),
        (vec![key("list"), Step::At(2)], How::Missing),
    ]);
    let longer = json!({"list": [1, 2, 3, 4]});
    assert_eq!(paths(&compare(&seat, &longer, &Kinds::permissions())), [(
        vec![key("list"), Step::At(3)],
        How::Extra
    )]);
    // The same lists as a set differ by the items alone.
    let as_set = Kinds::permissions().set(&["list"]);
    assert_eq!(paths(&compare(&json!({"list": [1, 2]}), &file, &as_set)), [
    ]);
}

// Fails if a produced key is compared by value, or taken as there where the file lacks it.
#[test]
fn a_produced_key_is_compared_only_for_being_there() {
    let kinds = Kinds::permissions().produced(&["env", "REGION"]);
    let seat = json!({"model": "m"});
    assert_eq!(
        compare(
            &seat,
            &json!({"model": "m", "env": {"REGION": "any value"}}),
            &kinds
        ),
        []
    );
    assert_eq!(paths(&compare(&seat, &json!({"model": "m"}), &kinds)), [(
        vec![key("env"), key("REGION")],
        How::Missing
    )]);
    // A seat that holds a value for it makes no difference either way.
    let held = json!({"model": "m", "env": {"REGION": "a"}});
    assert_eq!(
        compare(
            &held,
            &json!({"model": "m", "env": {"REGION": "b"}}),
            &kinds
        ),
        []
    );
}

// Fails if a path is given by a value, or a missing, extra or differing path is not given.
#[test]
fn each_differing_path_is_given_by_how_and_none_by_its_value() {
    let seat =
        json!({"a": {"b": "SENTINEL_seat", "c": 1}, "only_seat": "SENTINEL_seat", "same": true});
    let file =
        json!({"a": {"b": "SENTINEL_file", "d": 2}, "only_file": "SENTINEL_file", "same": true});
    let found = compare(&seat, &file, &Kinds::permissions());
    assert_eq!(paths(&found), [
        (vec![key("a"), key("b")], How::Differs),
        (vec![key("a"), key("c")], How::Missing),
        (vec![key("a"), key("d")], How::Extra),
        (vec![key("only_file")], How::Extra),
        (vec![key("only_seat")], How::Missing),
    ]);
    assert!(!format!("{found:?}").contains("SENTINEL"));
    assert_eq!(compare(&seat, &seat, &Kinds::permissions()), []);
    // A value of another kind than the seat's differs.
    assert_eq!(
        paths(&compare(
            &json!({"a": [1]}),
            &json!({"a": {"x": 1}}),
            &Kinds::permissions()
        )),
        [(vec![key("a")], How::Differs)]
    );
}

/// A produced key row, and a guarded list of an array and of the permissions' two sides.
fn loaded() -> seats::Rows {
    let d = tempfile::tempdir().unwrap();
    let put = |rel: &str, text: &str| {
        let path = d.path().join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    put(
        "registry/keys.toml",
        "[[surface_key]]\nid = \"threshold\"\nkey = [\"FIXTURE_THRESHOLD\"]\nform = \"variable\"\n\
         produced = true\nmiss = \"report\"\n",
    );
    put(
        "lists/base.json",
        "{\"permissions\": {\"allow\": [\"Read\"]}, \"enabledMcpjsonServers\": [\"notes\"]}",
    );
    let lists = BTreeMap::from([("base".to_string(), "lists/base.json".to_string())]);
    seats::load(&Content::new(d.path(), Vec::new()).lists(lists)).expect("the rows load")
}

// Fails if the kinds of the rows leave out a produced key, a guarded array or a side of the
// permissions.
#[test]
fn the_kinds_of_the_rows_are_their_guarded_sets_and_their_produced_keys() {
    let lists: Vec<RecordedList> = serde_json::from_value(json!([
        {"key": ["enabledMcpjsonServers"], "shape": "items", "allowed": {"notes": []}, "denied": {}},
        {"key": ["permissions"], "shape": "sides", "allowed": {"Read": []}, "denied": {}},
    ]))
    .unwrap();
    let kinds = Kinds::of(&loaded(), &lists);
    let seat = json!({"permissions": {"allow": ["Read"], "deny": []}, "enabledMcpjsonServers": ["a", "b"]});
    let file = json!({"permissions": {"allow": ["Read"], "deny": []}, "enabledMcpjsonServers": ["b", "a"]});
    // The array a guarded key holds is a set, and the produced key is asked for.
    assert_eq!(paths(&compare(&seat, &file, &kinds)), [(
        vec![key("env"), key("FIXTURE_THRESHOLD")],
        How::Missing
    )]);
}
