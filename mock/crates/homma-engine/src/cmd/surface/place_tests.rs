//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The place writer: two runs at once both land, every key the call does not
//! own comes back as it was, a file that is no JSON object is refused and left,
//! the lists are owned whole, homma's user hook registrations that no row
//! gives are taken away and every other kept, and a second run renames
//! nothing.

use std::collections::BTreeMap;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::{Duration, Instant};

use homma_api::surface_keys::{PlaceWriter, Reachable};
use homma_api::{AbsPath, Denied};
use homma_org::seats::{self, Content};
use homma_org::surface_keys::{Guarded, Laid, layout};
use serde_json::{Value, json};

use super::place::{Hooks, Ours, Owned, Writer};

/// The file in a child's directory that makes the first test below a writer
/// there; it holds the letter of the keys the child writes.
const CHILD: &str = "write-keys-as-a-child";
/// The file beside it naming the directory of the places.
const PLACES: &str = "places";
const RUNS: usize = 20;

/// The places of a fixture: the user settings under `dir/config` and the
/// project's local settings under `dir/clone/.claude`, the clone's common git
/// directory `dir/clone/.git`.
pub(super) fn writer(dir: &Path) -> Writer {
    std::fs::create_dir_all(dir.join("config")).unwrap();
    std::fs::create_dir_all(dir.join("clone/.claude")).unwrap();
    std::fs::create_dir_all(dir.join("clone/.git")).unwrap();
    let home = AbsPath::new(dir.join("home")).unwrap();
    Writer::new(
        &AbsPath::new(dir.join("config")).unwrap(),
        &AbsPath::new(dir.join("clone")).unwrap(),
        &AbsPath::new(dir.join("clone/.git")).unwrap(),
        &Denied::under_home(&home),
    )
    .unwrap()
}

/// The keys `probe_<letter><n>` for every letter and run, each a setting of
/// a number, laid out by the generator.
pub(super) fn laid(letters: &[char]) -> Vec<Laid> {
    let d = tempfile::tempdir().unwrap();
    let mut rows = String::new();
    for l in letters {
        for n in 0 .. RUNS {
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
    .at(Reachable::UserSettings)
    .to_vec()
}

pub(super) fn owned(laid: Vec<Laid>) -> Owned {
    Owned {
        laid,
        lists: Vec::new(),
        hooks: None,
        whole: true,
    }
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
        for one in laid(&[letter]) {
            let mut some = owned(vec![one]);
            some.whole = false;
            w.write(Reachable::UserSettings, some).unwrap();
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
    let mut set = owned(laid(&['a']).into_iter().take(1).collect());
    set.lists = vec![(vec!["permissions".into(), "allow".into()], json!(["Read"]))];
    w.write(Reachable::UserSettings, set).unwrap();
    let after = read(&file);
    assert_eq!(after["probe_a0"], json!(0));
    assert_eq!(after["permissions"]["allow"], json!(["Read"]));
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
        let err = w
            .write(
                Reachable::ProjectSettings,
                owned(laid(&['a']).into_iter().take(1).collect()),
            )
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
    let mut set = owned(Vec::new());
    set.lists = vec![
        (
            vec!["permissions".into(), "allow".into()],
            json!(["Kept", "New"]),
        ),
        (vec!["permissions".into(), "deny".into()], json!([])),
    ];
    w.write(Reachable::UserSettings, set).unwrap();
    let after = read(&file);
    assert_eq!(after["permissions"]["allow"], json!(["Kept", "New"]));
    assert_eq!(after["permissions"]["deny"], json!([]));
}

#[test]
fn a_user_hook_registration_of_homma_s_no_row_gives_is_taken_away_and_every_other_kept() {
    let dir = tempfile::tempdir().unwrap();
    let w = writer(dir.path());
    let ws = dir.path().join("ws");
    let file = dir.path().join("config/settings.json");
    let mine = |run: &str| format!("{}/scripts/{run}", ws.display());
    std::fs::write(
        &file,
        serde_json::to_string(&json!({"hooks": {
            "PreToolUse": [{"matcher": "Bash", "hooks": [
                {"type": "command", "command": mine("withdrawn")},
                {"type": "command", "command": "/elsewhere/theirs"}
            ]}],
            "Stop": [{"hooks": [{"type": "command", "command": format!("{} 'x'", mine("gone"))}]}],
            "Notification": [{"hooks": [{"type": "command", "command": "/elsewhere/notify"}]}]
        }}))
        .unwrap(),
    )
    .unwrap();
    let given = json!({"matcher": "Bash", "hooks": [{"type": "command", "command": mine("kept"), "timeout": 5}]});
    let mut set = owned(Vec::new());
    set.hooks = Some(Hooks {
        ours:  Ours::Under(ws.clone()),
        given: vec![("PreToolUse".into(), given.clone())],
    });
    w.write(Reachable::UserSettings, set).unwrap();
    let after = read(&file);
    let hooks = &after["hooks"];
    assert_eq!(
        hooks["Notification"],
        json!([{"hooks": [{"type": "command", "command": "/elsewhere/notify"}]}])
    );
    assert!(hooks.get("Stop").is_none(), "{after}");
    let commands: Vec<&str> = hooks["PreToolUse"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|g| g["hooks"].as_array().unwrap())
        .map(|h| h["command"].as_str().unwrap())
        .collect();
    assert_eq!(
        commands,
        ["/elsewhere/theirs", mine("kept").as_str()],
        "{after}"
    );
}

#[test]
fn a_second_run_over_the_same_set_renames_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let w = writer(dir.path());
    let file = dir.path().join("config/settings.json");
    std::fs::write(&file, "{\"theirs\": [1, 2]}").unwrap();
    let laid = laid(&['a']);
    w.write(Reachable::UserSettings, owned(laid.clone()))
        .unwrap();
    let first = std::fs::metadata(&file).unwrap();
    let bytes = std::fs::read(&file).unwrap();
    std::thread::sleep(Duration::from_millis(20));
    w.write(Reachable::UserSettings, owned(laid)).unwrap();
    let second = std::fs::metadata(&file).unwrap();
    assert_eq!(first.ino(), second.ino(), "renamed again");
    assert_eq!(first.mtime_nsec(), second.mtime_nsec());
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
    assert!(
        !dir.path().join("config/settings.json.homma-new").exists(),
        "a new file is left"
    );
}
