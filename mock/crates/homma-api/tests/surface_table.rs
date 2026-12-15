//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `[surface]`: the entries a workspace adds to the guarded list, the guarded
//! lists by name, and the words of the blessing. No key says where rows lie.

use homma_api::SurfaceConfig;

fn table(text: &str) -> Result<SurfaceConfig, toml::de::Error> {
    toml::from_str(text)
}

#[test]
fn a_surface_table_reads_its_guarded_entries_lists_and_blessing() {
    let t = table(
        "guarded = [[\"telemetry\", \"endpoint\"], [\"GLADE_TOKEN\"]]\nblessing = \"blessed as \
         listed\"\n[lists]\nbase = \"lists/base.json\"\nwide = \"lists/wide.json\"\n",
    )
    .unwrap();
    let guarded: Vec<&[String]> = t.guarded.iter().map(|e| e.levels()).collect();
    assert_eq!(guarded, [
        &["telemetry".to_string(), "endpoint".to_string()][..],
        &["GLADE_TOKEN".to_string()][..],
    ]);
    let lists: Vec<(&str, &str)> = t
        .lists
        .iter()
        .map(|(name, path)| (name.as_str(), path.as_str()))
        .collect();
    assert_eq!(lists, vec![
        ("base", "lists/base.json"),
        ("wide", "lists/wide.json")
    ]);
    assert_eq!(t.blessing.as_deref(), Some("blessed as listed"));
}

#[test]
fn an_empty_surface_table_adds_no_entry_names_no_list_and_has_no_blessing() {
    let t = table("").unwrap();
    assert!(t.guarded.is_empty());
    assert!(t.lists.is_empty());
    assert_eq!(t.blessing, None);
}

#[test]
fn a_surface_table_refuses_every_key_it_does_not_know_naming_it() {
    for key in ["rows", "values", "places"] {
        let err = table(&format!("{key} = \"registry\"\n")).unwrap_err();
        assert!(err.to_string().contains(key), "`{key}`: {err}");
    }
}

#[test]
fn a_guarded_entry_with_no_level_is_refused() {
    let err = table("guarded = [[]]\n").unwrap_err();
    assert!(err.to_string().contains("no level"), "{err}");
    // the control: one level is an entry
    assert!(table("guarded = [[\"GLADE_TOKEN\"]]\n").is_ok());
}
