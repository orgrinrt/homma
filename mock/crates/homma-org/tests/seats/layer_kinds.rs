//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The kinds homma's checks run over are the kinds homma's layer declares, so
//! a kind joins every check when it joins the layer; and a refusal of the
//! registry is printed by its kind, key, field and place, never by the value it
//! carries as written.

use homma_org::seats::{self, Content};
use mockspace_registry::Scalar;

use super::head::{committed, one_naming, refused};
use super::{CLASSES, SEATS, put};

const MANIFEST: &str = "[workspace]\nname = \"w\"\n";

/// The kinds homma's layer declares, read off its text as the registry's
/// declarations are written, and not through homma's code.
fn declared_by_the_layer() -> Vec<String> {
    let layer: toml::Table = toml::from_str(seats::KINDS).unwrap();
    let mut kinds: Vec<String> = layer["registry"]["namespace"]
        .as_array()
        .unwrap()
        .iter()
        .map(|ns| ns["key"].as_str().unwrap().to_string())
        .collect();
    kinds.sort();
    kinds
}

#[test]
fn the_kinds_the_checks_run_over_are_the_kinds_homma_s_layer_declares() {
    let mut ran_over: Vec<String> = seats::homma_kinds()
        .iter()
        .map(|k| (*k).to_string())
        .collect();
    ran_over.sort();
    assert_eq!(ran_over, declared_by_the_layer());
}

#[test]
fn an_untracked_layer_declaring_any_kind_of_the_layer_is_refused() {
    for kind in declared_by_the_layer() {
        let d = tempfile::tempdir().unwrap();
        let declaring = format!(
            "[[registry.namespace]]\nkey = \"{kind}\"\n\n[[registry.namespace.field]]\nname = \
             \"note\"\ntype = \"string\"\n"
        );
        let content = Content::new(d.path(), vec![
            ("homma.toml".into(), MANIFEST.into()),
            ("homma.local.toml".into(), declaring),
        ]);
        let lines: Vec<String> = seats::overlay_check(&content, &["homma.local.toml".into()])
            .iter()
            .map(|r| r.line().to_string())
            .collect();
        assert_eq!(lines.len(), 1, "`{kind}`: {lines:?}");
        assert!(lines[0].contains(&format!("`{kind}`")), "{lines:?}");
    }
}

#[test]
fn a_new_row_file_holding_a_row_of_any_kind_of_the_layer_is_refused_by_name() {
    for kind in declared_by_the_layer() {
        let d = committed();
        put(
            d.path(),
            "registry/added.toml",
            &format!("[[{kind}]]\nid = \"added\"\n"),
        );
        one_naming(&refused(d.path()), "registry/added.toml", "new");
    }
}

#[test]
fn a_field_of_any_kind_of_the_layer_retyped_by_a_higher_layer_is_refused() {
    let kinds = seats::kinds().unwrap();
    for kind in declared_by_the_layer() {
        let declared = kinds.get(&kind).unwrap();
        for field in &declared.fields {
            let ty = if field.ty.to_string() == "integer" { "string" } else { "integer" };
            let layer = format!(
                "[[registry.namespace]]\nkey = \"{kind}\"\n\n[[registry.namespace.field]]\nname = \
                 \"{}\"\ntype = \"{ty}\"\n",
                field.name
            );
            let d = tempfile::tempdir().unwrap();
            put(d.path(), "registry/classes.toml", CLASSES);
            put(d.path(), "registry/seats.toml", SEATS);
            let content = Content::new(d.path(), vec![("homma.toml".into(), layer)]);
            let lines: Vec<String> = seats::load(&content)
                .unwrap_err()
                .iter()
                .map(|r| r.line().to_string())
                .collect();
            assert!(
                lines
                    .iter()
                    .any(|l| { l.contains(&format!("`{}` of `{kind}`", field.name)) }),
                "`{kind}::{}`: {lines:?}",
                field.name
            );
        }
    }
}

#[test]
fn a_reference_of_any_kind_of_the_layer_to_a_kind_of_the_layer_naming_no_row_is_refused() {
    let kinds = seats::kinds().unwrap();
    let ours = declared_by_the_layer();
    let mut seen = 0;
    for kind in &ours {
        let declared = kinds.get(kind).unwrap();
        for field in &declared.fields {
            let Scalar::Row(target) = &field.ty.scalar else {
                continue;
            };
            if !ours.contains(target) {
                continue;
            }
            seen += 1;
            let list = field.ty.to_string().ends_with("[]");
            let named = if list { "[\"nowhere\"]" } else { "\"nowhere\"" };
            let mut row = format!("[[{kind}]]\nid = \"probe\"\n{} = {named}\n", field.name);
            for other in &declared.fields {
                if other.required && other.name != field.name {
                    let x = if other.ty.to_string().ends_with("[]") { "[\"x\"]" } else { "\"x\"" };
                    row.push_str(&format!("{} = {x}\n", other.name));
                }
            }
            let d = tempfile::tempdir().unwrap();
            put(d.path(), "registry/classes.toml", CLASSES);
            put(d.path(), "registry/seats.toml", SEATS);
            put(d.path(), "registry/probe.toml", &row);
            let lines: Vec<String> = seats::load(&Content::new(d.path(), Vec::new()))
                .unwrap_err()
                .iter()
                .map(|r| r.line().to_string())
                .collect();
            // The name no row answers is not printed; the field and the words
            // that no row answers it are.
            assert!(
                lines.iter().any(|l| {
                    l.contains("no row answers") && l.contains(&format!("`{}`", field.name))
                }),
                "`{kind}::{}`: {lines:?}",
                field.name
            );
            assert!(
                !lines.iter().any(|l| l.contains("nowhere")),
                "`{kind}::{}`: {lines:?}",
                field.name
            );
        }
    }
    assert!(seen > 0, "no field of the layer names a kind of the layer");
}

#[test]
fn a_refusal_of_the_registry_carrying_a_written_value_is_printed_without_it() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/classes.toml", CLASSES);
    put(
        d.path(),
        "registry/seats.toml",
        "[[seat]]\nid = \"coord\"\ndescription = \"A seat.\"\nclasses = \"SENTINEL_held_value\"\n",
    );
    let lines: Vec<String> = seats::load(&Content::new(d.path(), Vec::new()))
        .unwrap_err()
        .iter()
        .map(|r| r.line().to_string())
        .collect();
    let line = lines
        .iter()
        .find(|l| l.contains("classes"))
        .unwrap_or_else(|| panic!("the field is named: {lines:?}"));
    for part in ["seat", "coord", "classes", "registry/seats.toml"] {
        assert!(line.contains(part), "`{part}` is not named: {line}");
    }
    for l in &lines {
        assert!(!l.contains("SENTINEL"), "a written value was printed: {l}");
    }
}
