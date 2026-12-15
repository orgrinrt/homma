//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The layout of a write, over every row times every place: a place the
//! generator reaches holds the row's value at the key's path, a place a person
//! writes holds nothing of it but the `env` copy of a variable, and a secret
//! is written nowhere. Read without a file.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use homma_org::seats::{self, Content, Rows};
use homma_org::surface_keys::{Guarded, Put, SurfaceValue, layout};

const FORMS: [&str; 3] = ["setting", "variable", "account"];

const BY_HAND: [&[&str]; 4] = [&[], &["env_dialog"], &["setup_env"], &["account", "env_dialog"]];

/// Every value a row may hold, `none` being a key only classes give.
const VALUES: [(&str, &str); 9] = [
    ("text", "text = \"SENTINEL_layout_text\""),
    ("number", "number = 7"),
    ("flag", "flag = true"),
    ("items", "items = [\"a\", \"b\"]\nitem_field = \"name\""),
    ("absent", "absent = true"),
    ("produced", "produced = true"),
    ("unput", "produced = true"),
    ("secret", "secret = true"),
    ("none", ""),
];

/// One row of the matrix: its id, its form, its by-hand places and the word
/// of its value.
struct Case {
    id:      String,
    form:    &'static str,
    by_hand: &'static [&'static str],
    value:   &'static str,
}

/// Whether the read of a row refuses this combination, so it has no layout.
fn refused_by_the_read(form: &str, by_hand: &[&str], value: &str) -> bool {
    (form == "variable" && value == "flag")
        || (value == "secret" && by_hand.is_empty() && form != "account")
}

/// Every combination the read passes.
fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    for form in FORMS {
        for (h, by_hand) in BY_HAND.iter().enumerate() {
            for (value, _) in VALUES {
                if refused_by_the_read(form, by_hand, value) {
                    continue;
                }
                out.push(Case {
                    id: format!("{form}_{h}_{value}"),
                    form,
                    by_hand,
                    value,
                });
            }
        }
    }
    out
}

fn put_file(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// The rows of every case, one file.
fn rows(cases: &[Case]) -> Rows {
    let mut text = String::new();
    for c in cases {
        let fields = VALUES.iter().find(|(w, _)| *w == c.value).unwrap().1;
        let by_hand: Vec<String> = c.by_hand.iter().map(|p| format!("\"{p}\"")).collect();
        let key = if c.form == "variable" {
            format!("\"probe_{}\"", c.id)
        } else {
            format!("\"probe\", \"{}\"", c.id)
        };
        text.push_str(&format!(
            "[[surface_key]]\nid = \"{}\"\nkey = [{key}]\nform = \"{}\"\nby_hand = [{}]\n{fields}\n\n",
            c.id,
            c.form,
            by_hand.join(", ")
        ));
    }
    let d = tempfile::tempdir().unwrap();
    put_file(d.path(), "registry/keys.toml", &text);
    seats::load(&Content::new(d.path(), Vec::new())).unwrap_or_else(|r| {
        panic!(
            "the rows read: {:?}",
            r.iter().map(|r| r.line().to_string()).collect::<Vec<_>>()
        )
    })
}

/// The value the classes give at a key only classes give, and the value
/// handed in for a produced row.
fn given(cases: &[Case]) -> BTreeMap<String, SurfaceValue> {
    cases
        .iter()
        .filter(|c| c.value == "none")
        .map(|c| (c.id.clone(), SurfaceValue::Number(5)))
        .collect()
}

fn produced(cases: &[Case]) -> BTreeMap<String, SurfaceValue> {
    cases
        .iter()
        .filter(|c| c.value == "produced")
        .map(|c| (c.id.clone(), SurfaceValue::Text("handed".into())))
        .collect()
}

/// What a place the generator reaches holds of a case, as the design says
/// it: the path and what is put there, or nothing.
fn expected(c: &Case) -> Option<(Vec<String>, Put)> {
    if c.form == "account" || c.value == "secret" || c.value == "unput" {
        return None;
    }
    let reached =
        c.by_hand.is_empty() || (c.form == "variable" && c.by_hand.contains(&"env_dialog"));
    if !reached {
        return None;
    }
    let path = if c.form == "variable" {
        vec!["env".to_string(), format!("probe_{}", c.id)]
    } else {
        vec!["probe".to_string(), c.id.clone()]
    };
    let value = match c.value {
        "text" => SurfaceValue::Text("SENTINEL_layout_text".into()),
        "number" => SurfaceValue::Number(7),
        "flag" => SurfaceValue::Flag(true),
        "items" => {
            SurfaceValue::Items {
                items:      vec!["a".into(), "b".into()],
                item_field: Some("name".into()),
            }
        },
        "absent" => return Some((path, Put::Take)),
        "produced" => SurfaceValue::Text("handed".into()),
        _ => SurfaceValue::Number(5),
    };
    let value = match (c.form, value) {
        ("variable", SurfaceValue::Number(n)) => SurfaceValue::Text(n.to_string()),
        (_, v) => v,
    };
    Some((path, Put::Set(value)))
}

#[test]
fn every_row_times_every_place_holds_the_value_where_the_generator_reaches_and_nothing_else() {
    let cases = cases();
    let rows = rows(&cases);
    let laid =
        layout(Guarded::shipped(), &rows, &given(&cases), &produced(&cases)).unwrap_or_else(|r| {
            panic!(
                "a layout: {:?}",
                r.iter().map(ToString::to_string).collect::<Vec<_>>()
            )
        });
    for reached in laid.places() {
        let place = reached.reached();
        let at = laid.at(reached);
        for c in &cases {
            let found: Vec<(Vec<String>, Put)> = at
                .iter()
                .filter(|l| l.row().as_str() == c.id)
                .map(|l| (l.path().to_vec(), l.put().clone()))
                .collect();
            let want: Vec<(Vec<String>, Put)> = expected(c).into_iter().collect();
            assert_eq!(found, want, "the row `{}` at `{}`", c.id, place.as_str());
        }
        assert_eq!(
            at.len(),
            cases.iter().filter_map(expected).count(),
            "nothing is laid at `{}` that no row gives",
            place.as_str()
        );
    }
}

#[test]
fn a_secret_is_written_to_no_place_by_its_path_or_its_name() {
    let cases = cases();
    let rows = rows(&cases);
    let laid = layout(Guarded::shipped(), &rows, &given(&cases), &produced(&cases)).unwrap();
    for reached in laid.places() {
        let place = reached.reached();
        for l in laid.at(reached) {
            assert!(
                !l.row().as_str().ends_with("_secret"),
                "a secret is laid at `{}`: {:?}",
                place.as_str(),
                l.path()
            );
        }
    }
}

#[test]
fn a_set_with_a_guarded_row_gives_no_layout_and_a_line_for_the_row() {
    let d = tempfile::tempdir().unwrap();
    put_file(
        d.path(),
        "registry/keys.toml",
        "[[surface_key]]\nid = \"allowed\"\nkey = [\"permissions\", \"allow\"]\nform = \
         \"setting\"\nitems = [\"Read\"]\n\n[[surface_key]]\nid = \"fine\"\nkey = [\"effortLevel\"]\nform \
         = \"setting\"\nnumber = 3\n",
    );
    let rows = seats::load(&Content::new(d.path(), Vec::new())).unwrap();
    let refused = layout(
        Guarded::shipped(),
        &rows,
        &BTreeMap::new(),
        &BTreeMap::new(),
    )
    .expect_err("no layout");
    let lines: Vec<String> = refused.iter().map(ToString::to_string).collect();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with("refused permissions.allow ("),
        "{}",
        lines[0]
    );
}
