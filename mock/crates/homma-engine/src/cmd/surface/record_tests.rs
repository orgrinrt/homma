//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The write record: a write takes away every key the record of its place
//! holds that the set no longer gives, which is `stale` until then, records
//! the new set, and never takes away a key no write of homma's set.

use homma_api::surface_keys::{PlaceWriter, Reachable};
use serde_json::json;

use super::place_tests::{laid, owned, read, writer};

#[test]
fn a_key_homma_set_that_the_set_no_longer_gives_is_stale_and_then_taken_away() {
    for (place, file, record) in [
        (
            Reachable::UserSettings,
            "config/settings.json",
            "config/homma/written.toml",
        ),
        (
            Reachable::ProjectSettings,
            "clone/.claude/settings.local.json",
            "clone/.git/homma/written.toml",
        ),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let w = writer(dir.path());
        let file = dir.path().join(file);
        std::fs::write(&file, "{\"theirs\": true}").unwrap();
        let all = laid(&['a']);
        let (kept, gone) = (all[.. 2].to_vec(), all[2 ..].to_vec());
        w.write(place, owned(all.clone())).unwrap();
        assert!(dir.path().join(record).is_file(), "the record of {place:?}");
        assert!(w.stale(place, &owned(all.clone())).unwrap().is_empty());
        let stale = w.stale(place, &owned(kept.clone())).unwrap();
        let mut want: Vec<Vec<String>> = gone.iter().map(|l| l.path().to_vec()).collect();
        want.sort();
        assert_eq!(stale, want, "{place:?}");
        w.write(place, owned(kept.clone())).unwrap();
        let after = read(&file);
        assert_eq!(after["theirs"], json!(true), "{after}");
        for l in &kept {
            assert!(after.get(&l.path()[0]).is_some(), "{after}");
        }
        for l in &gone {
            assert!(after.get(&l.path()[0]).is_none(), "{after}");
        }
        assert!(w.stale(place, &owned(kept)).unwrap().is_empty());
    }
}

#[test]
fn a_key_no_write_of_homma_s_set_is_never_taken_away_or_stale() {
    let dir = tempfile::tempdir().unwrap();
    let w = writer(dir.path());
    let file = dir.path().join("config/settings.json");
    let all = laid(&['a']);
    std::fs::write(&file, "{\"theirs\": 1, \"probe_a5\": 1}").unwrap();
    let set: Vec<_> = all
        .iter()
        .filter(|l| l.path()[0] != "probe_a5")
        .cloned()
        .collect();
    w.write(Reachable::UserSettings, owned(set.clone()))
        .unwrap();
    w.write(Reachable::UserSettings, owned(Vec::new())).unwrap();
    let after = read(&file);
    assert_eq!(after, json!({"theirs": 1, "probe_a5": 1}));
    assert!(
        w.stale(Reachable::UserSettings, &owned(Vec::new()))
            .unwrap()
            .is_empty()
    );
}
