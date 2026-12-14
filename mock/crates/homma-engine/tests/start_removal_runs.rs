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

use support::left::{Seen, seen};
use support::removals::{
    Sandbox,
    busy_retried,
    end_held,
    end_started,
    naming,
    own,
    plant,
    removal,
    running,
    text,
};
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

/// Whether the record holds the step `id` running.
fn step_running(sandbox: &Sandbox, id: &str) -> bool {
    let rec = sandbox.record();
    rec.get("steps")
        .and_then(|s| s.as_array())
        .is_some_and(|steps| {
            steps
                .iter()
                .any(|s| s["id"].as_str() == Some(id) && s["outcome"].as_str() == Some("running"))
        })
}

// Fails where the sandbox leaves behind what its start runs once a test fails before its wait: the
// process of the steps and the program of its step, which stops itself and so never ends, are then
// still there after the sandbox is dropped. Whatever is found there outside the test's own session
// is ended by the test before it asserts, each through a descriptor on it read again after it is
// taken, so no process outlives it either way.
#[test]
fn removal_sandbox_ends_what_its_start_runs_where_a_test_fails_before_the_wait() {
    let sandbox = Sandbox::new();
    let marker = sandbox.base.join("stopped-step");
    let step = format!(
        "[[start_step]]\nid = \"stopped\"\ndescription = \"d\"\nlimit = 300\nrun = [\"sh\", \"-c\", \
         \"kill -STOP $$ # {}\"]\n\n[[seat_class]]\nid = \"taking\"\ndescription = \"d\"\nsteps = \
         [\"stopped\"]\n",
        marker.display()
    );
    sandbox.content("", &step);
    let engine = sandbox.engine.clone();
    let out = sandbox.start(&[], r#"{"source": "startup"}"#);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    // A timed wait, bounded: the step's program is seen to have begun before the test fails.
    let began = std::time::Instant::now();
    while !step_running(&sandbox, "stopped") {
        assert!(
            began.elapsed() < std::time::Duration::from_secs(120),
            "the step never began: {:?}",
            sandbox.record()
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let _dropped_as_it_unwinds = sandbox;
        panic!("an assertion that fails before the wait");
    }));
    assert!(failed.is_err());
    let marker = marker.display().to_string();
    let (_, own_session) =
        own().expect("the test's own session cannot be read, so nothing is ended");
    let mut left = running(&engine);
    left.extend(naming(&marker));
    for pid in &left {
        if let Some(was) = seen(*pid).filter(|s| s.session != own_session) {
            end_held(*pid, &was);
        }
    }
    assert!(left.is_empty(), "left running after the sandbox: {left:?}");
}

/// A process the test started, ended through the handle the test holds on it and waited on when
/// dropped.
struct Started(std::process::Child);

impl Drop for Started {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// `program` made to sleep, run with `dir` as its home, its configuration directory and its working
/// directory and nothing else of the test's environment, each asserted to lie under `dir`.
fn sleeping(program: &std::path::Path, dir: &std::path::Path) -> std::process::Command {
    let (home, config) = (dir.join("home"), dir.join("config"));
    for place in [&home, &config] {
        std::fs::create_dir_all(place).unwrap();
        assert!(place.starts_with(dir), "{} lies outside", place.display());
    }
    let mut cmd = std::process::Command::new(program);
    cmd.arg("300")
        .env_clear()
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", &config)
        .current_dir(dir);
    cmd
}

// Fails where the sandbox signals a number by what an earlier reading gave of it, with no reading
// after its descriptor is taken: the process the test started, whose number that reading gave as
// another executable, another session or another start time, is then ended. The same reading as it
// is now ends it.
#[test]
fn removal_sandbox_signals_no_number_read_again_as_another_process() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    let mut child = Started(
        sleeping(std::path::Path::new("/bin/sleep"), &base)
            .spawn()
            .unwrap(),
    );
    let pid = i32::try_from(child.0.id()).unwrap();
    let now = seen(pid).expect("the started process reads");
    let others = [
        Seen {
            exe: Some(std::path::PathBuf::from("/nowhere/homma-engine")),
            ..now.clone()
        },
        Seen {
            session: now.session + 1,
            ..now.clone()
        },
        Seen {
            started: format!("{}0", now.started),
            ..now.clone()
        },
    ];
    for was in &others {
        assert!(!end_held(pid, was), "no signal is sent for {was:?}");
        assert!(
            child.0.try_wait().unwrap().is_none(),
            "the process stays for {was:?}"
        );
    }
    assert!(end_held(pid, &now), "the process as it reads now is ended");
    assert!(
        child.0.wait().unwrap().code().is_none(),
        "it ended by a signal"
    );
}

// Fails where the sandbox ends what its engine runs with the test's own group and session unread:
// the process of a copied program, in a group of its own under the test's temporary directory, is
// then ended, and no error says why.
#[test]
fn removal_sandbox_ends_nothing_where_the_tests_own_group_and_session_are_unread() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    let copy = base.join("copied-sleep");
    std::fs::copy("/bin/sleep", &copy).unwrap();
    let mut cmd = sleeping(&copy, &base);
    std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
    let mut child = Started(busy_retried(|| cmd.spawn()));
    let pid = i32::try_from(child.0.id()).unwrap();
    assert_eq!(
        running(&copy),
        [pid],
        "the copy runs once, as the test's child"
    );
    let why = end_started(&copy, None).expect_err("nothing is ended with no reading of its own");
    assert!(why.contains("cannot be read"), "{why}");
    assert!(
        child.0.try_wait().unwrap().is_none(),
        "the copy's process stays"
    );
}
