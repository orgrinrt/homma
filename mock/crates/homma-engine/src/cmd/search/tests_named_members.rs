//! A member an `in` names is asked whether or not `members` is on, and no other member is.

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use homma_api::SearchConfig;
use muisti::repo::Words;
use muisti::{Header, Source, Store};

use super::discover::{Place, narrowed, places};
use super::tests_alone::ask;
use super::*;

/// A planted workspace: a content repository and two members, each member's index holding one
/// word of its own.
struct Planted {
    _dir:    tempfile::TempDir,
    root:    PathBuf,
    members: Vec<(String, PathBuf)>,
}

impl Planted {
    fn members(&self) -> Vec<(String, PathBuf)> {
        self.members.clone()
    }
}

fn plant() -> Planted {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("content");
    let mut members = Vec::new();
    for (name, word) in [("alpha", "saturation"), ("beta", "cavitation")] {
        let path = dir.path().join(name);
        init(&path);
        let index = path.join(".git/mockspace/search.sqlite");
        std::fs::create_dir_all(index.parent().unwrap()).unwrap();
        let mut store = Store::open(&index, Header::new("words", NonZeroUsize::MIN)).unwrap();
        store
            .upsert(
                &Source::new("one.md", format!("# One\n\n{word}\n").as_bytes()),
                &mut Words,
            )
            .unwrap();
        members.push((name.to_string(), path));
    }
    init(&root);
    Planted {
        _dir: dir,
        root,
        members,
    }
}

fn init(path: &Path) {
    std::fs::create_dir_all(path).unwrap();
    let ok = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(["init", "-q"])
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git init in {}", path.display());
}

fn names(places: &[Place]) -> Vec<&str> {
    places.iter().map(|p| p.name.as_str()).collect()
}

fn named(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| (*n).to_string()).collect()
}

/// The places a run asks, `members` as the `[search]` table says and `only` as `in` names.
fn asked_places(w: &Planted, members: bool, only: &[&str]) -> anyhow::Result<Vec<Place>> {
    let table = SearchConfig {
        members,
        ..SearchConfig::default()
    };
    let only = named(only);
    narrowed(
        places(&w.root, "content", &table, w.members(), &only)?,
        &only,
    )
}

#[test]
fn a_member_named_in_in_is_asked_without_members_and_no_other_is() {
    let w = plant();
    let got = asked_places(&w, false, &["alpha"]).unwrap();
    assert_eq!(names(&got), vec!["alpha"]);
    // The answer comes from that member alone: its word is found and the other member's is not.
    let alpha = ask(&got, &Asked::words("saturation"), 10, SystemTime::now());
    assert_eq!(alpha.hits.len(), 1, "{:?}", alpha.indexes);
    let beta = ask(&got, &Asked::words("cavitation"), 10, SystemTime::now());
    assert!(beta.hits.is_empty(), "{:?}", beta.hits);
    // THE CONTROL: with no `in` and no `members`, no member is asked.
    assert!(asked_places(&w, false, &[]).unwrap().is_empty());
}

#[test]
fn a_preset_whose_in_names_a_member_asks_it_without_members() {
    let w = plant();
    let value: toml::Value = toml::from_str("[presets.one]\nin = [\"beta\"]\n").unwrap();
    let table: SearchConfig = value.try_into().unwrap();
    let words = vec!["cavitation".to_string()];
    let asked = Asked::compose(&words, Some("one"), &table, Vec::new(), Vec::new()).unwrap();
    assert_eq!(asked.only, vec!["beta"]);
    let got = asked_places(&w, false, &["beta"]).unwrap();
    assert_eq!(names(&got), vec!["beta"]);
    let out = ask(&got, &asked, 10, SystemTime::now());
    assert_eq!(out.hits.len(), 1, "{:?}", out.indexes);
}

#[test]
fn a_name_no_index_carries_is_refused_with_the_members_among_the_names() {
    let w = plant();
    let err = asked_places(&w, false, &["gamma"]).unwrap_err().to_string();
    assert!(err.contains("`gamma`"), "{err}");
    assert!(err.ends_with("the indexes are: alpha, beta"), "{err}");
    // THE CONTROL: the list is the same where `members` is on.
    let on = asked_places(&w, true, &["gamma"]).unwrap_err().to_string();
    assert_eq!(err, on);
    // THE CONTROL: a name that exists is not refused.
    assert!(asked_places(&w, false, &["beta"]).is_ok());
}

#[test]
fn members_alone_still_asks_every_member() {
    let w = plant();
    let got = asked_places(&w, true, &[]).unwrap();
    assert_eq!(names(&got), vec!["alpha", "beta"]);
    // `in` with `members` on still narrows to the one named.
    let one = asked_places(&w, true, &["beta"]).unwrap();
    assert_eq!(names(&one), vec!["beta"]);
}
