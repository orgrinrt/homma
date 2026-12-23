//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma search` and `homma fetch` through the binary while another process holds an index they ask:
//! each answers from it as it stands, within the bound the manifest gives.
#![cfg(feature = "search")]

mod support;

use std::num::NonZeroUsize;
use std::path::Path;
use std::time::Duration;

use muisti::repo::Words;
use muisti::{Corpus, Embedder, Header, Store};
use support::corpus::index;
use support::{bin, clone_at, git_in, minimal_config_toml};

const URL: &str = "https://example.invalid/pier";

/// A workspace that waits for no writer, whose one corpus is asked by a search, by the group beside it and
/// by a fetch, and which holds the page fetched.
fn workspace() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    clone_at(d.path(), "ws", None);
    let ws = d.path().join("ws");
    let notes = ws.join("notes");
    std::fs::create_dir_all(notes.join(".muisti")).unwrap();
    std::fs::write(notes.join("muisti.toml"), "").unwrap();
    std::fs::write(notes.join(".gitignore"), ".muisti/\n").unwrap();
    std::fs::write(
        notes.join("pier.md"),
        format!("# The pier\n\nA lantern, {URL}\n"),
    )
    .unwrap();
    std::fs::create_dir_all(ws.join("pages")).unwrap();
    std::fs::write(ws.join("pages/pier.html"), "the pier\n").unwrap();
    std::fs::write(
        ws.join("pages/pier.toml"),
        format!("url = \"{URL}\"\nfile = \"pier.html\"\n"),
    )
    .unwrap();
    std::fs::write(
        ws.join("homma.toml"),
        format!(
            "{}\n[search]\nwait_secs = 0\nbeside = [\"notes\"]\n\n[search.presets.notes]\nin = \
             [\"ws/notes\"]\n\n[fetch]\nstores = [\"pages\"]\nbeside = [\"notes\"]\n",
            minimal_config_toml()
        ),
    )
    .unwrap();
    git_in(&ws, &["add", "."]);
    index(&notes, &Corpus::new(&notes));
    d
}

fn answer(ws: &Path, args: &[&str]) -> serde_json::Value {
    let out = bin()
        .args(["--output", "json"])
        .args(args)
        .current_dir(ws)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    serde_json::from_slice(&out.stdout).unwrap()
}

// Mutation that fails it: the key not handed to the search, whose line then names another bound.
#[test]
fn a_held_index_is_asked_as_it_stands_by_a_search_and_by_a_fetch() {
    let d = workspace();
    let ws = d.path().join("ws");
    let dimension = NonZeroUsize::new(Words.dimension()).unwrap();
    let held = Store::open_writer(
        ws.join("notes/.muisti/index.sqlite"),
        Header::new(Words.model(), dimension),
        Duration::ZERO,
    )
    .unwrap();
    std::fs::write(ws.join("notes/late.md"), "# Late\n\nA lantern.\n").unwrap();
    let got = answer(&ws, &["search", "lantern"]);
    let paths = |hits: &serde_json::Value| {
        let mut paths: Vec<String> = hits
            .as_array()
            .unwrap()
            .iter()
            .map(|h| h["path"].as_str().unwrap().to_string())
            .collect();
        paths.sort();
        paths
    };
    assert_eq!(paths(&got["hits"]), ["pier.md"], "{got}");
    let currency = &got["indexes"][0]["currency"];
    assert_eq!(
        (&currency["state"], &currency["files"]),
        (&"behind".into(), &1.into())
    );
    let why = currency["why"].as_str().unwrap();
    assert!(
        why.contains("another writer holds it") && why.contains("waits 0 s"),
        "{why}"
    );
    let page = answer(&ws, &["fetch", URL]);
    assert_eq!(paths(&page["cited"][0]["hits"]), ["pier.md"], "{page}");
    // THE CONTROL: let go, it is brought current.
    drop(held);
    let got = answer(&ws, &["search", "lantern"]);
    assert_eq!(paths(&got["hits"]), ["late.md", "pier.md"], "{got}");
}
