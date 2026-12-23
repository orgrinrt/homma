//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma search --spoken` and `--class` through the binary, over a corpus whose index records who
//! wrote it and one whose index does not.

#![cfg(feature = "search")]

mod support;

use std::num::NonZeroUsize;
use std::path::Path;

use muisti::repo::{DocClass, Words};
use muisti::{Corpus, Embedder, Header, Store};
use support::{bin, clone_at, git_in, minimal_config_toml};

/// A document with a word in the text around a quote, and another in the speaker's quote.
const NOTE: &str = "# The gate\n\nThe lantern beside the gate is slow.\n\nAnswered:\n\n> Leave the \
                    harbour alone.\n";

/// A workspace whose one corpus is `notes`, its index built of what `authored` makes of the corpus
/// before [`NOTE`] is written, so every search brings it current first.
fn workspace(authored: impl FnOnce(Corpus) -> Corpus) -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    clone_at(dir.path(), ".", None);
    let cfg = dir.path().join("homma.toml");
    std::fs::write(&cfg, minimal_config_toml()).unwrap();
    let notes = dir.path().join("notes");
    std::fs::create_dir_all(notes.join(".muisti")).unwrap();
    std::fs::write(notes.join("muisti.toml"), "").unwrap();
    std::fs::write(notes.join(".gitignore"), ".muisti/\n").unwrap();
    std::fs::write(notes.join("first.md"), "# First\n\nNothing asked for.\n").unwrap();
    git_in(dir.path(), &["add", "notes"]);
    index(&notes, &authored(Corpus::new(&notes)));
    std::fs::write(notes.join("gate.md"), NOTE).unwrap();
    let cfg = cfg.to_str().unwrap().to_string();
    (dir, cfg)
}

/// Build the index of `corpus` where a search looks for the one of `notes`.
fn index(notes: &Path, corpus: &Corpus) {
    let mut words = Words;
    let dimension = NonZeroUsize::new(words.dimension()).unwrap();
    let file = notes.join(".muisti/index.sqlite");
    let mut store = Store::open(&file, Header::new(words.model(), dimension)).unwrap();
    muisti::index(&mut store, corpus, &mut words, |_| {}).unwrap();
}

/// The hits of `homma search <args>` as path and line, and the notes on the corpus's own line.
fn search(cfg: &str, args: &[&str]) -> (Vec<(String, u64)>, String) {
    let out = bin()
        .args(["-c", cfg, "--output", "json", "search"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "{args:?}: {out:?}");
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let hits = doc["hits"].as_array().unwrap();
    let hits = hits
        .iter()
        .map(|h| {
            (
                h["path"].as_str().unwrap().to_string(),
                h["line"].as_u64().unwrap(),
            )
        })
        .collect();
    let indexes = doc["indexes"].as_array().unwrap();
    assert_eq!(indexes.len(), 1, "{indexes:?}");
    (hits, indexes[0]["notes"].to_string())
}

/// The one hit of `gate.md` at `line`.
fn gate(line: u64) -> [(String, u64); 1] {
    [("gate.md".to_string(), line)]
}

/// `corpus` with a class for its text and a speaker for its quotes.
fn authored(corpus: Corpus) -> Corpus {
    corpus.class(DocClass::Research).speaker("Answered")
}

// Mutation that fails it: either filter not handed to the index, or the class or the speaker lost, by
// the build or by the refresh the search makes.
#[test]
fn a_corpus_that_declares_its_class_and_its_speaker_is_narrowed_by_both() {
    let (_dir, cfg) = workspace(authored);
    // `harbour` stands in the speaker's quote and `lantern` in the text around it.
    for spoken in [&["--spoken"][..], &["--class", "human"]] {
        let (hits, notes) = search(&cfg, &[spoken, &["harbour"]].concat());
        assert_eq!(hits, gate(7), "{spoken:?}: {notes}");
        let (hits, notes) = search(&cfg, &[spoken, &["lantern"]].concat());
        assert!(hits.is_empty(), "{spoken:?}: {hits:?} {notes}");
    }
    let (hits, notes) = search(&cfg, &["--class", "research", "lantern"]);
    assert_eq!(hits, gate(3), "{notes}");
    let (hits, notes) = search(&cfg, &["--class", "research", "harbour"]);
    assert!(hits.is_empty(), "{hits:?} {notes}");
    // A listing takes a document whole, and one with a quote in it is the speaker's.
    let (hits, notes) = search(&cfg, &["--spoken"]);
    assert_eq!(hits, gate(1), "{notes}");
    let (hits, notes) = search(&cfg, &["--class", "research"]);
    let listed = |file: &str| hits.iter().any(|(path, _)| path == file);
    assert!(listed("first.md") && !listed("gate.md"), "{hits:?} {notes}");
}

// Mutation that fails it: a corpus that declares nobody answered as though it had, or left out of
// the answer with nothing said.
#[test]
fn a_corpus_that_declares_neither_keeps_nothing_under_either_and_says_so() {
    let (_dir, cfg) = workspace(|corpus| corpus);
    for filter in [&["--spoken"][..], &["--class", "human"]] {
        let (hits, notes) = search(&cfg, &[filter, &["harbour"]].concat());
        assert!(hits.is_empty(), "{filter:?}: {hits:?}");
        assert!(notes.contains("holds no speaker"), "{filter:?}: {notes}");
    }
    // The control: the same word with no filter reaches the document.
    let (hits, _) = search(&cfg, &["harbour"]);
    assert_eq!(hits.len(), 1, "{hits:?}");
}
