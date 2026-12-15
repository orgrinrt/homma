//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The place writer: two runs at once both land, every key the call does not
//! own comes back as it was, a file that is no JSON object is refused and left,
//! the lists are owned whole, and a second run renames nothing.

use std::collections::BTreeMap;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::{Duration, Instant};

use homma_api::surface_keys::PlaceWriter;
use homma_api::{AbsPath, Denied};
use homma_org::seats::{self, Content};
use homma_org::surface_keys::{
    Guarded,
    Layout,
    PlaceGiven,
    ReachedPlace,
    RecordedCalls,
    RecordedList,
    WrittenBy,
    layout,
};
use serde_json::{Value, json};

use super::place::Writer;

/// The file in a child's directory that makes the first test below a writer
/// there; it holds the letter of the keys the child writes.
const CHILD: &str = "write-keys-as-a-child";
/// The file beside it naming the directory of the places.
const PLACES: &str = "places";
const RUNS: usize = 20;

/// The places of a fixture: the user settings under `dir/config` and the
/// project's local settings under `dir/clone/.claude`.
pub(super) fn writer(dir: &Path) -> Writer {
    std::fs::create_dir_all(dir.join("config")).unwrap();
    std::fs::create_dir_all(dir.join("clone/.claude")).unwrap();
    // The record's directory lies beside the clone and not in it: a `.git` made by hand in the clone
    // is a repository git does not read, which every ask of git refuses, while this clone is a
    // directory in no repository, where nothing is asked.
    std::fs::create_dir_all(dir.join("git")).unwrap();
    let home = AbsPath::new(dir.join("home")).unwrap();
    Writer::new(
        &AbsPath::new(dir.join("config")).unwrap(),
        &AbsPath::new(dir.join("clone")).unwrap(),
        &AbsPath::new(dir.join("git")).unwrap(),
        &Denied::under_home(&home),
    )
    .unwrap()
}

/// The keys `probe_<letter><n>` for every letter and each of `runs`, each a
/// setting of a number, laid out by the generator.
pub(super) fn laid(letters: &[char], runs: usize) -> Layout {
    let d = tempfile::tempdir().unwrap();
    let mut rows = String::new();
    for l in letters {
        for n in 0 .. runs {
            rows.push_str(&format!(
                "[[surface_key]]\nid = \"{l}{n}\"\nkey = [\"probe_{l}{n}\"]\nform = \"setting\"\nnumber \
                 = {n}\n\n"
            ));
        }
    }
    let path = d.path().join("registry/keys.toml");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, rows).unwrap();
    let rows = seats::load(&Content::new(d.path(), Vec::new())).unwrap();
    layout(
        Guarded::shipped(),
        &rows,
        &BTreeMap::new(),
        &BTreeMap::new(),
    )
    .unwrap()
}

/// The whole set `laid` gives `place`, with the guarded keys of `lists` at
/// the user settings.
pub(super) fn owned(laid: &Layout, place: ReachedPlace, lists: &[RecordedList]) -> PlaceGiven {
    let by = WrittenBy::new("clone".to_string(), "seat".to_string(), None);
    laid.given(
        place,
        Guarded::shipped().lists(lists).unwrap(),
        Guarded::shipped()
            .permissions(lists, &RecordedCalls::default())
            .unwrap(),
        Vec::new(),
        by,
    )
}

/// The guarded key `key`, spelled in `shape`, with the items `allowed` and
/// `denied`, as the binding record holds it.
fn recorded(key: &[&str], shape: &str, allowed: &[&str], denied: &[&str]) -> RecordedList {
    let items = |i: &[&str]| {
        i.iter()
            .map(|i| format!("{i:?} = [\"fixture\"]\n"))
            .collect::<String>()
    };
    toml::from_str(&format!(
        "key = {key:?}\nshape = {shape:?}\n[allowed]\n{}[denied]\n{}",
        items(allowed),
        items(denied)
    ))
    .unwrap()
}

pub(super) fn read(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// One test in two parts, as the lock's own: started alone in a child whose
/// directory holds [`CHILD`], it writes its keys one run at a time; otherwise
/// it starts two such children at once over one place and finds every key of
/// both there.
#[test]
fn two_writers_run_at_once_over_one_place_both_land() {
    if Path::new(CHILD).exists() {
        let letter = std::fs::read_to_string(CHILD)
            .unwrap()
            .trim()
            .chars()
            .next()
            .unwrap();
        let places = std::fs::read_to_string(PLACES).unwrap();
        let w = writer(Path::new(places.trim()));
        let laid = laid(&[letter], RUNS);
        for n in 0 .. RUNS {
            let one = laid.one(laid.user(), &format!("{letter}{n}"));
            w.write(laid.user(), one).unwrap();
        }
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let places = dir.path().join("places");
    std::fs::create_dir_all(&places).unwrap();
    std::fs::create_dir_all(places.join("config")).unwrap();
    std::fs::write(places.join("config/settings.json"), "{\"theirs\": 1}\n").unwrap();
    let mut children = Vec::new();
    for letter in ['a', 'b'] {
        let own = dir.path().join(letter.to_string());
        std::fs::create_dir_all(&own).unwrap();
        std::fs::write(own.join(CHILD), letter.to_string()).unwrap();
        std::fs::write(own.join(PLACES), places.to_string_lossy().as_bytes()).unwrap();
        let mut child = homma_fixture::alone(
            module_path!(),
            "two_writers_run_at_once_over_one_place_both_land",
        );
        child.current_dir(&own);
        children.push(child.output_in_background());
    }
    let start = Instant::now();
    for child in children {
        let out = child.join().unwrap();
        homma_fixture::passed(&out);
    }
    assert!(start.elapsed() < Duration::from_secs(120));
    let file = read(&places.join("config/settings.json"));
    assert_eq!(file["theirs"], json!(1), "{file}");
    for l in ['a', 'b'] {
        for n in 0 .. RUNS {
            assert_eq!(file[format!("probe_{l}{n}")], json!(n), "{file}");
        }
    }
}

/// A command run to its end on a thread of its own, so two run at once.
trait InBackground {
    fn output_in_background(self) -> std::thread::JoinHandle<std::process::Output>;
}

impl InBackground for std::process::Command {
    fn output_in_background(mut self) -> std::thread::JoinHandle<std::process::Output> {
        std::thread::spawn(move || self.output().unwrap())
    }
}

#[test]
fn every_key_the_call_does_not_own_nested_ones_too_comes_back_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let w = writer(dir.path());
    let theirs = json!({
        "nested": {"deep": [1, {"flag": true, "text": "kept"}], "other": null},
        "permissions": {"ask": ["Bash(rm)"], "defaultMode": "plan"},
        "probe_a0": 99,
        "env": {"THEIRS": "1"}
    });
    let file = dir.path().join("config/settings.json");
    std::fs::write(&file, serde_json::to_string_pretty(&theirs).unwrap()).unwrap();
    let laid = laid(&['a'], 1);
    let set = owned(&laid, laid.user(), &[recorded(
        &["permissions"],
        "sides",
        &["Read"],
        &[],
    )]);
    w.write(laid.user(), set).unwrap();
    let after = read(&file);
    assert_eq!(after["probe_a0"], json!(0));
    assert_eq!(after["permissions"]["allow"], json!(["Read"]));
    assert_eq!(after["permissions"]["deny"], json!([]));
    assert_eq!(after["nested"], theirs["nested"]);
    assert_eq!(after["env"], theirs["env"]);
    assert_eq!(after["permissions"]["ask"], theirs["permissions"]["ask"]);
    assert_eq!(
        after["permissions"]["defaultMode"],
        theirs["permissions"]["defaultMode"]
    );
    assert_eq!(after.as_object().unwrap().len(), 4, "{after}");
}

#[test]
fn a_file_that_is_no_json_object_is_refused_by_path_line_and_column_and_left_as_it_was() {
    for (text, at) in [
        (
            "{\n  \"a\": 1,\n  \"b\": ,\n}\n",
            Some("settings.local.json:3:"),
        ),
        ("[1, 2]\n", None),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let w = writer(dir.path());
        let file = dir.path().join("clone/.claude/settings.local.json");
        std::fs::write(&file, text).unwrap();
        let laid = laid(&['a'], 1);
        let err = w
            .write(laid.project(), owned(&laid, laid.project(), &[]))
            .expect_err("refused");
        let said = format!("{err:#}");
        assert!(said.contains("settings.local.json"), "{said}");
        match at {
            Some(at) => assert!(said.contains(at), "line and column: {said}"),
            None => assert!(said.contains("no JSON object"), "{said}"),
        }
        assert!(
            !said.contains("\"b\""),
            "the parser's message quotes the file: {said}"
        );
        assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
    }
}

#[test]
fn the_lists_are_owned_whole_and_a_withdrawn_line_is_gone() {
    let dir = tempfile::tempdir().unwrap();
    let w = writer(dir.path());
    let file = dir.path().join("config/settings.json");
    std::fs::write(
        &file,
        r#"{"permissions": {"allow": ["Withdrawn", "Kept"], "deny": ["Old"]}}"#,
    )
    .unwrap();
    let laid = laid(&[], 0);
    let set = owned(&laid, laid.user(), &[recorded(
        &["permissions"],
        "sides",
        &["Kept", "New"],
        &[],
    )]);
    w.write(laid.user(), set).unwrap();
    let after = read(&file);
    assert_eq!(after["permissions"]["allow"], json!(["Kept", "New"]));
    assert_eq!(after["permissions"]["deny"], json!([]));
}

#[test]
fn a_second_run_over_the_same_set_renames_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let w = writer(dir.path());
    let file = dir.path().join("config/settings.json");
    std::fs::write(&file, "{\"theirs\": [1, 2]}").unwrap();
    let laid = laid(&['a'], RUNS);
    w.write(laid.user(), owned(&laid, laid.user(), &[]))
        .unwrap();
    let first = std::fs::metadata(&file).unwrap();
    let bytes = std::fs::read(&file).unwrap();
    std::thread::sleep(Duration::from_millis(20));
    w.write(laid.user(), owned(&laid, laid.user(), &[]))
        .unwrap();
    let second = std::fs::metadata(&file).unwrap();
    assert_eq!(first.ino(), second.ino(), "renamed again");
    assert_eq!(first.mtime_nsec(), second.mtime_nsec());
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
    assert!(
        !dir.path().join("config/settings.json.homma-new").exists(),
        "a new file is left"
    );
}

#[test]
fn a_write_whose_record_cannot_land_leaves_no_key_it_set_unrecorded() {
    let dir = tempfile::tempdir().unwrap();
    let w = writer(dir.path());
    let file = dir.path().join("config/settings.json");
    let first = laid(&['a'], 1);
    w.write(first.user(), owned(&first, first.user(), &[]))
        .unwrap();
    // The record's replacing write cannot land: the name of its new file is
    // taken by a directory that is not empty.
    let blocked = dir.path().join("config/homma/written.toml.homma-new");
    std::fs::create_dir_all(blocked.join("in-the-way")).unwrap();
    let both = laid(&['a', 'b'], 1);
    assert!(
        w.write(both.user(), owned(&both, both.user(), &[]))
            .is_err()
    );
    let held = read(&file);
    let recorded = w.registered().unwrap();
    for key in ["probe_a0", "probe_b0"] {
        if held.get(key).is_some() {
            assert!(
                recorded.keys().iter().any(|l| l.as_slice() == [key]),
                "{key} is set and not recorded"
            );
        }
    }
    assert!(
        held.get("probe_a0").is_some(),
        "the first write's key is held"
    );
}

/// The places of a fixture whose host config directory is the denied `.claude` of the home
/// `dir/home`, as it is where `CLAUDE_CONFIG_DIR` is unset, and the directory itself.
fn writer_in_the_denied_config(dir: &Path) -> (anyhow::Result<Writer>, std::path::PathBuf) {
    let config = dir.join("home/.claude");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::create_dir_all(dir.join("clone/.claude")).unwrap();
    std::fs::create_dir_all(dir.join("git")).unwrap();
    let home = AbsPath::new(dir.join("home")).unwrap();
    let writer = Writer::new(
        &AbsPath::new(config.clone()).unwrap(),
        &AbsPath::new(dir.join("clone")).unwrap(),
        &AbsPath::new(dir.join("git")).unwrap(),
        &Denied::under_home(&home),
    );
    (writer, config)
}

/// The names in `dir`, sorted.
fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Every path under `dir` with what it holds: a file's bytes, a link's target, a directory as such.
fn held(dir: &Path) -> Vec<(std::path::PathBuf, String)> {
    let mut out = Vec::new();
    for name in names(dir) {
        let path = dir.join(name);
        let meta = std::fs::symlink_metadata(&path).unwrap();
        if meta.file_type().is_symlink() {
            let to = std::fs::read_link(&path).unwrap();
            out.push((path, format!("link {}", to.display())));
        } else if meta.is_dir() {
            out.push((path.clone(), "dir".to_string()));
            out.extend(held(&path));
        } else {
            let text = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
            out.push((path, text));
        }
    }
    out
}

#[test]
fn a_write_in_the_denied_config_directory_lands_the_file_and_the_record_and_nothing_else() {
    let dir = tempfile::tempdir().unwrap();
    let (w, config) = writer_in_the_denied_config(dir.path());
    let w = w.unwrap();
    let laid = laid(&['a'], 3);
    w.write(laid.user(), owned(&laid, laid.user(), &[]))
        .unwrap();
    assert!(
        read(&config.join("settings.json"))
            .get("probe_a0")
            .is_some()
    );
    assert!(config.join("homma/written.toml").is_file());
    assert_eq!(names(&config.join("homma")), ["written.toml"]);
    let beside: Vec<String> = names(&config)
        .into_iter()
        .filter(|n| n != "settings.json" && n != "homma")
        .collect();
    assert!(beside.is_empty(), "{beside:?} written beside the place");
}

#[test]
fn a_second_run_in_the_denied_config_directory_renames_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (w, config) = writer_in_the_denied_config(dir.path());
    let w = w.unwrap();
    let laid = laid(&['a'], 3);
    w.write(laid.user(), owned(&laid, laid.user(), &[]))
        .unwrap();
    let files = [config.join("settings.json"), config.join("homma/written.toml")];
    let first: Vec<_> = files
        .iter()
        .map(|f| (std::fs::metadata(f).unwrap(), std::fs::read(f).unwrap()))
        .collect();
    std::thread::sleep(Duration::from_millis(20));
    w.write(laid.user(), owned(&laid, laid.user(), &[]))
        .unwrap();
    for (file, (was, bytes)) in files.iter().zip(first) {
        let now = std::fs::metadata(file).unwrap();
        assert_eq!(was.ino(), now.ino(), "{} renamed again", file.display());
        assert_eq!(was.mtime_nsec(), now.mtime_nsec());
        assert_eq!(std::fs::read(file).unwrap(), bytes);
    }
}

#[test]
fn a_record_that_leads_to_another_file_of_the_denied_config_directory_is_still_refused() {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("home/.claude");
    std::fs::create_dir_all(config.join("homma")).unwrap();
    std::fs::write(config.join(".credentials.json"), "secret").unwrap();
    std::os::unix::fs::symlink("../.credentials.json", config.join("homma/written.toml")).unwrap();
    let before = held(&config);
    let (refused, _) = writer_in_the_denied_config(dir.path());
    let line = refused
        .err()
        .expect("the record was taken for homma's")
        .to_string();
    assert!(
        line.contains("which is outside the workspace root"),
        "{line}"
    );
    assert_eq!(held(&config), before);
}

#[test]
fn a_record_directory_that_links_to_the_config_directory_is_refused_and_leaves_every_file() {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("home/.claude");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::write(config.join(".credentials.json"), "secret").unwrap();
    std::os::unix::fs::symlink(&config, config.join("homma")).unwrap();
    let before = held(&config);
    let (refused, _) = writer_in_the_denied_config(dir.path());
    let line = refused
        .err()
        .expect("the link was taken for the record's directory");
    let line = line.to_string();
    assert!(line.contains("homma"), "{line}");
    assert!(line.contains("resolves to"), "{line}");
    assert_eq!(held(&config), before);
}

#[test]
fn a_record_directory_that_links_to_another_directory_under_the_config_directory_is_refused_and_leaves_every_file()
 {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("home/.claude");
    std::fs::create_dir_all(config.join("projects")).unwrap();
    std::fs::write(config.join("projects/notes"), "secret").unwrap();
    std::os::unix::fs::symlink(config.join("projects"), config.join("homma")).unwrap();
    let before = held(&config);
    let (refused, _) = writer_in_the_denied_config(dir.path());
    let line = refused
        .err()
        .expect("the link was taken for the record's directory")
        .to_string();
    assert!(line.contains("homma"), "{line}");
    assert!(line.contains("resolves to"), "{line}");
    assert_eq!(held(&config), before);
}

#[test]
fn a_record_directory_that_links_outside_the_config_directory_is_refused_and_leaves_every_file() {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("home/.claude");
    let outside = dir.path().join("elsewhere");
    std::fs::create_dir_all(&config).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(config.join(".credentials.json"), "secret").unwrap();
    std::fs::write(outside.join("notes"), "other").unwrap();
    std::os::unix::fs::symlink(&outside, config.join("homma")).unwrap();
    let before = (held(&config), held(&outside));
    let (refused, _) = writer_in_the_denied_config(dir.path());
    let line = refused
        .err()
        .expect("the link was taken for the record's directory")
        .to_string();
    assert!(line.contains("homma"), "{line}");
    assert!(line.contains("resolves to"), "{line}");
    assert_eq!((held(&config), held(&outside)), before);
}

#[test]
fn a_record_directory_of_the_clone_that_links_elsewhere_is_refused_and_leaves_every_file() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("config")).unwrap();
    std::fs::create_dir_all(dir.path().join("clone/.claude")).unwrap();
    std::fs::create_dir_all(dir.path().join("git")).unwrap();
    let outside = dir.path().join("elsewhere");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("notes"), "other").unwrap();
    std::os::unix::fs::symlink(&outside, dir.path().join("git/homma")).unwrap();
    let before = (held(&dir.path().join("git")), held(&outside));
    let home = AbsPath::new(dir.path().join("home")).unwrap();
    let refused = Writer::new(
        &AbsPath::new(dir.path().join("config")).unwrap(),
        &AbsPath::new(dir.path().join("clone")).unwrap(),
        &AbsPath::new(dir.path().join("git")).unwrap(),
        &Denied::under_home(&home),
    );
    let line = refused
        .err()
        .expect("the link was taken for the record's directory")
        .to_string();
    assert!(line.contains("homma"), "{line}");
    assert!(line.contains("resolves to"), "{line}");
    assert_eq!((held(&dir.path().join("git")), held(&outside)), before);
}
