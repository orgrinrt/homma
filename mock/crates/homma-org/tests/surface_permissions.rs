//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The permission lines reach the writer by a route of their own: the two sides
//! come from the recorded lists under `permissions` and the recorded calls, and
//! no guarded list's key lies there.

use homma_org::surface_keys::route::Side;
use homma_org::surface_keys::{Guarded, PermissionGiven, RecordedCalls, RecordedList};
use serde_json::{Value, json};

fn list(value: Value) -> RecordedList {
    serde_json::from_value(value).unwrap()
}

fn calls(value: Value) -> RecordedCalls {
    serde_json::from_value(value).unwrap()
}

fn side(given: &[PermissionGiven], side: Side) -> Vec<String> {
    let at = given
        .iter()
        .find(|g| g.key().side() == side)
        .unwrap_or_else(|| panic!("no side {side:?}"));
    at.items()
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect()
}

fn permissions_list() -> RecordedList {
    list(json!({
        "key": ["permissions"],
        "shape": "sides",
        "allowed": { "Read": ["c"], "Bash(homma search)": ["c"] },
        "denied": {}
    }))
}

fn the_calls() -> RecordedCalls {
    calls(json!({
        "allowed": { "Bash(homma search)": ["c"], "Bash(homma search *)": ["c"] },
        "denied": { "Bash(homma search)": ["d"], "WebFetch": ["d"] }
    }))
}

#[test]
fn the_allow_side_is_the_lists_and_the_allowed_calls_less_every_denied_line_and_the_deny_side_the_denied_calls()
 {
    let given = Guarded::shipped()
        .permissions(&[permissions_list()], &the_calls())
        .unwrap();
    assert_eq!(given.len(), 2);
    assert_eq!(side(&given, Side::Allow), ["Bash(homma search *)", "Read"]);
    assert_eq!(side(&given, Side::Deny), ["Bash(homma search)", "WebFetch"]);
    // Each side's key is the path the host reads.
    assert_eq!(
        given
            .iter()
            .map(|g| g.key().path().join("."))
            .collect::<Vec<_>>(),
        ["permissions.allow", "permissions.deny"]
    );
}

#[test]
fn calls_alone_give_both_sides_and_nothing_is_given_where_there_are_none_and_no_list() {
    let given = Guarded::shipped().permissions(&[], &the_calls()).unwrap();
    assert_eq!(side(&given, Side::Allow), ["Bash(homma search *)"]);
    // The control: no list and no call gives no side.
    let none = Guarded::shipped()
        .permissions(&[], &RecordedCalls::default())
        .unwrap();
    assert!(none.is_empty());
    // A list under `permissions` and no call still gives both sides, the deny empty.
    let list_only = Guarded::shipped()
        .permissions(&[permissions_list()], &RecordedCalls::default())
        .unwrap();
    assert_eq!(side(&list_only, Side::Deny), Vec::<String>::new());
    assert_eq!(side(&list_only, Side::Allow), [
        "Bash(homma search)",
        "Read"
    ]);
}

#[test]
fn no_guarded_list_s_key_lies_under_permissions_and_a_list_elsewhere_is_given_as_before() {
    let other = list(json!({
        "key": ["enabledPlugins"],
        "shape": "switches",
        "allowed": { "a@b": ["c"] },
        "denied": {}
    }));
    let given = Guarded::shipped()
        .lists(&[permissions_list(), other])
        .unwrap();
    let keys: Vec<String> = given
        .iter()
        .map(|l| l.key().path().as_slice().join("."))
        .collect();
    assert_eq!(keys, ["enabledPlugins"]);
}
