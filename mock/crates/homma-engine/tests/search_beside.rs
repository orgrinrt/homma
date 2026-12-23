//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma search` through the binary in a workspace with a corpus of rules: the rules beside a
//! question's hits as `[search] beside` names them, and a citation by the corpus's own name.
#![cfg(feature = "search")]

mod support;

use std::path::Path;

use muisti::Corpus;
use support::corpus::index;
use support::{bin, clone_at, git_in, minimal_config_toml};

/// A workspace of two corpora, `notes` and `kept/rules`.
fn workspace() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    clone_at(d.path(), ".", None);
    std::fs::write(d.path().join("homma.toml"), minimal_config_toml()).unwrap();
    for (dir, file, text) in [
        (
            "notes",
            "pier.md",
            "# The pier\n\nThe lantern of the pier.\n",
        ),
        (
            "kept/rules",
            "Lit-At-Dusk.md",
            "# Lit at dusk\n\nA lantern is lit at dusk.\n",
        ),
    ] {
        let at = d.path().join(dir);
        std::fs::create_dir_all(at.join(".muisti")).unwrap();
        std::fs::write(at.join("muisti.toml"), "").unwrap();
        std::fs::write(at.join(".gitignore"), ".muisti/\n").unwrap();
        std::fs::write(at.join(file), text).unwrap();
        git_in(d.path(), &["add", dir]);
        index(&at, &Corpus::new(&at));
    }
    d
}

fn answer(root: &Path, words: &[&str]) -> serde_json::Value {
    let out = bin()
        .args(["--output", "json", "search"])
        .args(words)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    serde_json::from_slice(&out.stdout).unwrap()
}

/// The name of the one index of the workspace at `root` whose name ends with `dir`.
fn named(root: &Path, dir: &str) -> String {
    let all = answer(root, &["lantern"]);
    all["indexes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| i["name"].as_str())
        .find(|name| name.ends_with(dir))
        .unwrap_or_else(|| panic!("{all}"))
        .to_string()
}

// Mutation that fails it: the groups made and not put in the answer, or the names of the manifest not
// read.
#[test]
fn a_question_with_a_rule_on_its_subject_shows_the_rule_beside_its_hits() {
    let d = workspace();
    let (rules, notes) = (named(d.path(), "/rules"), named(d.path(), "/notes"));
    // THE CONTROL: with none named nothing stands beside.
    let asked = ["--in", notes.as_str(), "lantern"];
    assert!(answer(d.path(), &asked).get("beside").is_none());
    let manifest = d.path().join("homma.toml");
    let was = std::fs::read_to_string(&manifest).unwrap();
    std::fs::write(
        &manifest,
        format!(
            "{was}\n[search]\nbeside = [\"rules\"]\n\n[search.presets.rules]\nin = [\"{rules}\"]\n"
        ),
    )
    .unwrap();
    let got = answer(d.path(), &asked);
    assert_eq!(got["hits"].as_array().unwrap().len(), 1, "{got}");
    assert_eq!(got["hits"][0]["index"], notes.as_str());
    assert_eq!(got["beside"][0]["preset"], "rules");
    assert_eq!(
        got["beside"][0]["hits"][0]["path"], "Lit-At-Dusk.md",
        "{got}"
    );
}

// Mutation that fails it: the corpora not handed to the citation.
#[test]
fn a_citation_names_a_corpus_by_the_last_part_of_its_name() {
    let d = workspace();
    let got = answer(d.path(), &["rules::lit_at_dusk::3"]);
    assert_eq!(
        got["places"],
        serde_json::json!([{
            "path": "kept/rules/Lit-At-Dusk.md",
            "line": 3,
            "text": "A lantern is lit at dusk."
        }]),
        "{got}"
    );
}
