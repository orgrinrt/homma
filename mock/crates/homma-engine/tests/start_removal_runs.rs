//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Which starts run a seat's removals, what the record of a start holds of a removal a class keeps,
//! and a path written under the home taken at the run. Each run is a copy of the built engine in a
//! sandbox of its own, every root and every path a removal names lying under the sandbox, asserted
//! before the start runs.

#![cfg(target_os = "linux")]

mod support;

use support::removals::{Sandbox, plant, removal, text};
use support::seats::run_git;

/// The sandbox with the class `taking` removing `tidy`, whose one path is the file `a.txt` under
/// the root `roots`, planted; the file.
fn tidy(sandbox: &Sandbox) -> std::path::PathBuf {
    let roots = sandbox.base.join("roots");
    let file = roots.join("a.txt");
    plant(&file, "a");
    let row = removal("tidy", &[file.to_str().unwrap()]);
    sandbox.given(&[&roots], "", &["tidy"], &[row]);
    file
}

// Fails where a start that keeps the binding runs the seat's removals: with every start binding,
// the file planted again after the start that bound is taken by the one that keeps the binding.
#[test]
fn removal_runs_at_no_start_that_keeps_the_binding() {
    let sandbox = Sandbox::new();
    let file = tidy(&sandbox);
    let out = sandbox.bind_and_wait();
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(!file.exists(), "the start that binds takes it");
    plant(&file, "again");
    let kept = sandbox.start(&[], r#"{"source": "resume"}"#);
    assert_eq!(kept.status.code(), Some(0), "{}", text(&kept));
    let waited = sandbox.start(&["wait"], "");
    assert_eq!(waited.status.code(), Some(0), "{}", text(&waited));
    assert!(
        file.exists(),
        "the start that keeps the binding takes nothing"
    );
    assert_eq!(sandbox.paths("tidy")[0].1, "removed");
    let sources = sandbox.record()["sources"].clone();
    assert_eq!(
        sources,
        toml::Value::Array(vec!["startup".into(), "resume".into()])
    );
}

// Fails where a session with no binding runs a removal: with every start binding, the start of
// the session takes the file.
#[test]
fn removal_runs_in_no_session_with_no_binding() {
    let sandbox = Sandbox::new();
    let file = tidy(&sandbox);
    let out = sandbox.start(&[], r#"{"source": "resume"}"#);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    let waited = sandbox.start(&["wait"], "");
    assert_eq!(waited.status.code(), Some(0), "{}", text(&waited));
    assert!(file.exists(), "a session with no binding takes nothing");
    let rec = sandbox.record();
    assert!(rec.get("removals").is_none(), "{rec:?}");
}

// Fails where the start record does not hold a removal one class gives and another keeps as
// `kept` with the keeping class, or where that removal runs.
#[test]
fn removal_one_class_gives_and_another_keeps_is_recorded_kept_with_the_keeping_class() {
    let sandbox = Sandbox::new();
    let roots = sandbox.base.join("roots");
    let file = roots.join("a.txt");
    plant(&file, "a");
    let row = removal("tidy", &[file.to_str().unwrap()]);
    let keeping = "[[seat_class]]\nid = \"keeping\"\ndescription = \"d\"\nkeeps = [\"tidy\"]\n";
    sandbox.given(&[&roots], "", &["tidy"], &[row, keeping.to_string()]);
    let classes = sandbox.repo.join("registry/classes.toml");
    let text_was = std::fs::read_to_string(&classes).unwrap();
    let given = text_was.replace("\"taking\"]", "\"taking\", \"keeping\"]");
    assert_ne!(given, text_was, "the seat is given the class `keeping`");
    std::fs::write(&classes, given).unwrap();
    run_git(&sandbox.repo, &["commit", "-qam", "keeping"]);
    let out = sandbox.bind_and_wait();
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(file.exists(), "the kept removal is not run");
    let rec = sandbox.record();
    assert_eq!(
        rec.get("kept").and_then(|k| k.get("tidy")).cloned(),
        Some(toml::Value::Array(vec!["keeping".into()])),
        "{rec:?}"
    );
    assert!(rec.get("removals").is_none(), "{rec:?}");
}

// Fails where a path a row writes under the home is not read under the home of the run: the
// removal then fails as unreadable and the file stays.
#[test]
fn removal_of_a_path_under_the_home_is_taken_at_the_run() {
    let sandbox = Sandbox::new();
    let file = sandbox.home.join("area/x.txt");
    plant(&file, "x");
    let row = removal("home", &["~/area/x.txt"]);
    let root = std::path::Path::new("~/area");
    sandbox.given(&[root], "", &["home"], &[row]);
    let out = sandbox.bind_and_wait();
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    assert!(!file.exists(), "the file under the home is taken");
    assert_eq!(sandbox.paths("home"), [(
        "~/area/x.txt".to_string(),
        "removed".to_string(),
        String::new()
    )]);
    assert_eq!(sandbox.outcome("home"), "passed");
}

/// The variable naming the tree that the process of the steps gives every program it runs.
const TREE_VAR: &str = "HOMMA_START_TREE";

/// The variable naming the run count that the process of the steps gives a child of the start's
/// own.
const RUN_VAR: &str = "HOMMA_START_RUN";

// Fails where the child of a removal or the child of the listing writes its part of the record with
// no check of the run count it was started under: each, started under the count a start that bound
// has since raised, then writes into the new record. The same children started under the count the
// record holds show that each writes there.
#[test]
fn removal_children_started_under_a_count_a_bind_raised_write_nothing_into_the_new_record() {
    let sandbox = Sandbox::new();
    let roots = sandbox.base.join("roots");
    let file = roots.join("a.txt");
    plant(&file, "a");
    let row = removal("tidy", &[file.to_str().unwrap()]);
    sandbox.given(&[&roots], "found_seconds = 30\n", &["tidy"], &[row]);
    for _ in 0 .. 2 {
        let out = sandbox.bind_and_wait();
        assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    }
    let before = sandbox.record();
    let now = before["run"].as_integer().unwrap();
    assert_eq!(sandbox.paths("tidy")[0].1, "absent");
    let git_dir = sandbox.git_dir();
    let tree = git_dir.to_str().unwrap();
    let children = |run: i64| {
        let count = run.to_string();
        for verb in [&["start", "removal", "tidy"][..], &["start", "found"]] {
            let out = sandbox.run(&sandbox.repo, verb, &[(TREE_VAR, tree), (RUN_VAR, &count)]);
            assert_eq!(out.status.code(), Some(0), "{verb:?}: {}", text(&out));
        }
    };
    plant(&file, "again");
    plant(&roots.join("new.txt"), "n");
    children(now - 1);
    assert!(
        !file.exists(),
        "the child of the earlier count ran and took the path"
    );
    assert_eq!(
        sandbox.record(),
        before,
        "nothing of the earlier count is written"
    );
    plant(&file, "again");
    children(now);
    assert_eq!(sandbox.paths("tidy")[0].1, "removed");
    assert_eq!(sandbox.found()[0].1, ["new.txt"]);
}
