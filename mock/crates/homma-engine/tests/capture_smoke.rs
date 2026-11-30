//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma capture` through the binary: finding the transcript under a home
//! directory, writing into the store, and never writing over a capture.
//!
//! What the file holds is tested beside the command, over planted transcripts.

use std::path::{Path, PathBuf};

use assert_cmd::Command;
use predicates::prelude::*;

/// The binary, outside any agent session whatever shell runs the tests.
fn bin() -> Command {
    let mut c = Command::cargo_bin("homma-engine").expect("binary built");
    c.env_remove("CLAUDE_CODE_SESSION_ID");
    c
}

const SAID: &str = r#"{"type":"user","uuid":"a","timestamp":"2026-09-24T14:00:00Z","origin":{"kind":"human"},"message":{"content":"hello there"}}"#;
const MORE: &str = r#"{"type":"user","uuid":"b","timestamp":"2026-09-24T15:00:00Z","origin":{"kind":"human"},"message":{"content":"and more"}}"#;

/// A workspace with a manifest, and a home directory beside it.
fn workspace(dir: &Path) -> (PathBuf, PathBuf) {
    let root = dir.join("ws");
    let home = dir.join("home");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(root.join("homma.toml"), "[workspace]\nname = \"ws\"\n").unwrap();
    (root, home)
}

fn capture(root: &Path, home: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    bin()
        .env("HOME", home)
        .env("TZ", "UTC")
        .current_dir(root)
        .args(["-c", root.join("homma.toml").to_str().unwrap(), "capture"])
        .args(args)
        .assert()
}

fn store(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(root.join(".data/op-responses"))
        .map(|d| {
            d.map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

#[cfg(unix)]
#[test]
fn the_newest_transcript_under_home_is_read_into_the_store() {
    let dir = tempfile::tempdir().unwrap();
    let (real_root, home) = workspace(dir.path());
    // The workspace is reached through a link made here, so the real path and
    // the spelling the run is given always differ, whatever the platform's
    // temporary directory is.
    let root = dir.path().join("through-a-link");
    std::os::unix::fs::symlink(&real_root, &root).unwrap();
    let escaped = |at: &Path| -> PathBuf {
        let name: String = at
            .to_string_lossy()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        home.join(".claude/projects").join(name)
    };
    // The harness names the directory for the real path, links resolved, so
    // the spelling through the link holds a decoy that must not be read.
    let real = escaped(&root.canonicalize().unwrap());
    let linked = escaped(&root);
    assert_ne!(linked, real);
    std::fs::create_dir_all(&linked).unwrap();
    std::fs::write(linked.join("decoy.jsonl"), format!("{MORE}\n")).unwrap();
    std::fs::create_dir_all(&real).unwrap();
    std::fs::write(real.join("sess.jsonl"), format!("{SAID}\n")).unwrap();
    capture(&root, &home, &["--title", "First words"])
        .success()
        .stdout(predicate::str::contains("1 said, 0 asked"));
    let names = store(&root);
    assert_eq!(names, ["202609241400_first-words.md"]);
    let body = std::fs::read_to_string(root.join(".data/op-responses").join(&names[0])).unwrap();
    assert!(
        body.contains("source: sess\n") && body.contains("> hello there\n"),
        "{body}"
    );

    // Nothing new: nothing written, and it says so.
    capture(&root, &home, &["--title", "Again"])
        .success()
        .stdout(predicate::str::contains("nothing in sess after a"));
    assert_eq!(store(&root).len(), 1);

    // The session goes on, and the report is a document when asked for one.
    std::fs::write(real.join("sess.jsonl"), format!("{SAID}\n{MORE}\n")).unwrap();
    let out = bin()
        .env("HOME", &home)
        .env("TZ", "UTC")
        .current_dir(&root)
        .args(["--output", "json", "-c", root.join("homma.toml").to_str().unwrap()])
        .args(["capture", "--title", "More"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let v: serde_json::Value = serde_json::from_slice(&out).expect("a json document");
    assert_eq!(v["session"], "sess");
    assert_eq!(v["said"], 1);
    assert_eq!(v["asked"], 0);
    assert_eq!(v["after"], "a");
    assert!(
        v["written"]
            .as_str()
            .is_some_and(|p| p.ends_with("202609241500_more.md")),
        "{v}"
    );
}

#[test]
fn the_session_the_command_runs_inside_is_read_and_the_store_is_configured() {
    let dir = tempfile::tempdir().unwrap();
    let (root, home) = workspace(dir.path());
    std::fs::write(
        root.join("homma.toml"),
        "[workspace]\nname = \"ws\"\n\n[paths]\ncaptures = \"notes/said\"\n",
    )
    .unwrap();
    let real = root.canonicalize().unwrap();
    let name: String = real
        .to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let own = home.join(".claude/projects").join(name);
    std::fs::create_dir_all(&own).unwrap();
    std::fs::write(own.join("running.jsonl"), format!("{SAID}\n")).unwrap();
    // A headless session wrote a newer transcript beside it.
    std::fs::write(own.join("headless.jsonl"), format!("{MORE}\n")).unwrap();
    let f = std::fs::File::options()
        .write(true)
        .open(own.join("running.jsonl"))
        .unwrap();
    f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000))
        .unwrap();
    bin()
        .env("HOME", &home)
        .env("TZ", "UTC")
        .env("CLAUDE_CODE_SESSION_ID", "running")
        .current_dir(&root)
        .args(["-c", root.join("homma.toml").to_str().unwrap(), "capture"])
        .args(["--title", "Inside"])
        .assert()
        .success();
    let body = std::fs::read_to_string(root.join("notes/said/202609241400_inside.md"))
        .expect("written there");
    assert!(body.contains("source: running\n"), "{body}");
    assert!(store(&root).is_empty());
    // The control: outside a session, the newest is the headless one.
    capture(&root, &home, &["--title", "Outside"]).success();
    assert!(root.join("notes/said/202609241500_outside.md").is_file());
}

#[test]
fn no_home_is_refused_even_for_a_session_by_path() {
    // Without a home the places nothing may be written cannot be known, so a
    // run that would write stops, whichever way the transcript was named.
    let dir = tempfile::tempdir().unwrap();
    let (root, _) = workspace(dir.path());
    let t = dir.path().join("s.jsonl");
    std::fs::write(&t, format!("{SAID}\n")).unwrap();
    for session in [t.to_str().unwrap(), "s"] {
        bin()
            .env_remove("HOME")
            .env("TZ", "UTC")
            .current_dir(&root)
            .args(["-c", root.join("homma.toml").to_str().unwrap(), "capture"])
            .args(["--title", "No home", "--session", session])
            .assert()
            .failure()
            .stderr(predicate::str::contains("HOME"));
    }
    assert!(store(&root).is_empty());
    // The control: the same run with a home writes.
    capture(&root, &dir.path().join("home"), &[
        "--title",
        "No home",
        "--session",
        t.to_str().unwrap(),
    ])
    .success();
    assert_eq!(store(&root), ["202609241400_no-home.md"]);
}

/// Every file under `dir`, as paths relative to it.
fn every_file(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten() {
            let p = e.unwrap().path();
            if p.is_dir() {
                todo.push(p);
            } else {
                out.push(p.strip_prefix(dir).unwrap().to_path_buf());
            }
        }
    }
    out.sort();
    out
}

#[test]
fn a_store_in_a_denied_place_is_refused_and_nothing_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let (root, home) = workspace(dir.path());
    let t = dir.path().join("s.jsonl");
    std::fs::write(&t, format!("{SAID}\n")).unwrap();
    let session = t.to_str().unwrap();
    // The operator's own `.claude`, by flag.
    let claude = home.join(".claude/projects");
    capture(&root, &home, &[
        "--title",
        "x",
        "--session",
        session,
        "--into",
        claude.to_str().unwrap(),
    ])
    .failure()
    .stderr(predicate::str::contains("the capture store"));
    // A place the manifest denies, by flag.
    std::fs::write(
        root.join("homma.toml"),
        "deny = [{ path = \"~/theirs\", why = \"it is somebody else's\" }]\n\n\
         [workspace]\nname = \"ws\"\n",
    )
    .unwrap();
    let theirs = home.join("theirs/notes");
    capture(&root, &home, &[
        "--title",
        "x",
        "--session",
        session,
        "--into",
        theirs.to_str().unwrap(),
    ])
    .failure()
    .stderr(predicate::str::contains("somebody else's"));
    // And a denied place inside the workspace as the configured store.
    std::fs::write(
        root.join("homma.toml"),
        "deny = [{ path = \"vendored\", why = \"it is somebody else's\" }]\n\n\
         [workspace]\nname = \"ws\"\n\n[paths]\ncaptures = \"vendored/said\"\n",
    )
    .unwrap();
    capture(&root, &home, &["--title", "x", "--session", session])
        .failure()
        .stderr(predicate::str::contains("somebody else's"));
    assert!(every_file(&home).is_empty(), "{:?}", every_file(&home));
    assert!(!root.join("vendored").exists());
    assert!(store(&root).is_empty());
    // The control: a store beside the denied one is written.
    let beside = home.join("mine");
    capture(&root, &home, &[
        "--title",
        "x",
        "--session",
        session,
        "--into",
        beside.to_str().unwrap(),
    ])
    .success();
    assert_eq!(every_file(&home), [PathBuf::from("mine/202609241400_x.md")]);
}

#[test]
fn what_a_tool_typed_beside_the_transcript_is_left_out() {
    let dir = tempfile::tempdir().unwrap();
    let (root, home) = workspace(dir.path());
    let t = dir.path().join("s.jsonl");
    let compact = r#"{"type":"attachment","uuid":"c","timestamp":"2026-09-24T14:00:03Z","attachment":{"type":"queued_command","prompt":"/compact \"keep\"","commandMode":"prompt","origin":{"kind":"human"}}}"#;
    let go = r#"{"type":"user","uuid":"g","timestamp":"2026-09-24T14:00:06Z","origin":{"kind":"human"},"message":{"content":"<pasted_content id=\"1\">\nContinue\n</pasted_content id=\"1\">"}}"#;
    std::fs::write(&t, format!("{SAID}\n{compact}\n{go}\n")).unwrap();
    // The control first: with no record, both lines read as the person's.
    let first = dir.path().join("first");
    capture(&root, &home, &[
        "--title",
        "x",
        "--session",
        t.to_str().unwrap(),
        "--into",
        first.to_str().unwrap(),
    ])
    .success();
    let body = std::fs::read_to_string(first.join("202609241400_x.md")).unwrap();
    assert!(
        body.contains("/compact") && body.contains("Continue"),
        "{body}"
    );
    std::fs::write(
        dir.path().join("s.typed-by-tools.ndjson"),
        "{\"at\":\"2026-09-24T14:00:02Z\",\"text\":\"/compact \\\"keep\\\"\"}\n\
         {\"at\":\"2026-09-24T14:00:05Z\",\"text\":\"Continue\"}\n",
    )
    .unwrap();
    capture(&root, &home, &[
        "--title",
        "x",
        "--session",
        t.to_str().unwrap(),
    ])
    .success();
    let body = std::fs::read_to_string(root.join(".data/op-responses/202609241400_x.md")).unwrap();
    assert!(body.contains("> hello there"), "{body}");
    assert!(
        !body.contains("/compact") && !body.contains("Continue"),
        "{body}"
    );
    // A record that is not one refuses the run rather than keeping the lines.
    std::fs::write(
        dir.path().join("s.typed-by-tools.ndjson"),
        "{\"text\":\"x\"}\n",
    )
    .unwrap();
    capture(&root, &home, &[
        "--title",
        "y",
        "--session",
        t.to_str().unwrap(),
        "--into",
        first.to_str().unwrap(),
    ])
    .failure()
    .stderr(predicate::str::contains("no `at`"));
}

#[test]
fn a_transcript_line_left_cut_off_is_recovered_and_said_so() {
    let dir = tempfile::tempdir().unwrap();
    let (root, home) = workspace(dir.path());
    let t = dir.path().join("s.jsonl");
    // The start of one object, cut inside a string, and a whole one after it
    // on the same line: line 2 of the file.
    let head = r#"{"parentUuid":"p0","isSidechain":false,"message":{"role":"assistant","content":[{"type":"text","text":"a long reply that stops"#;
    std::fs::write(&t, format!("{SAID}\n{head}{MORE}\n")).unwrap();
    let said = capture(&root, &home, &[
        "--title",
        "Cut",
        "--session",
        t.to_str().unwrap(),
    ])
    .success()
    .stdout(predicate::str::contains("2 said, 0 asked"));
    // The loss is in the output: which line, and how many bytes before the
    // object went.
    let notice = format!(
        "transcript line 2 does not parse whole: read the object that ends it and dropped {} bytes before it",
        head.len()
    );
    // The number is the copy's line, and the warning names the copy.
    let copy = root.join(".transcripts/s.jsonl");
    said.stderr(predicate::str::contains(format!(
        "warning: {}: {notice}",
        copy.display()
    )));
    let names = store(&root);
    assert_eq!(names.len(), 1, "{names:?}");
    let body = std::fs::read_to_string(root.join(".data/op-responses").join(&names[0])).unwrap();
    assert!(
        body.contains("> hello there\n") && body.contains("> and more\n"),
        "{body}"
    );
    // Nothing new on a second run, and the line said once is not said again,
    // though it is still in the file.
    capture(&root, &home, &[
        "--title",
        "Again",
        "--session",
        t.to_str().unwrap(),
    ])
    .success()
    .stdout(predicate::str::contains("nothing in s after b"))
    .stderr(predicate::str::is_empty());
    assert_eq!(store(&root).len(), 1);
    // The control: a file with no cut line says nothing on stderr. It is
    // another session's, since the capture keeps its own copy of this one.
    let clean = dir.path().join("clean.jsonl");
    std::fs::write(&clean, format!("{SAID}\n{MORE}\n")).unwrap();
    capture(&root, &home, &[
        "--title",
        "Clean",
        "--session",
        clean.to_str().unwrap(),
    ])
    .success()
    .stderr(predicate::str::is_empty());
}

#[test]
fn an_answer_without_its_question_is_said_on_stderr() {
    let dir = tempfile::tempdir().unwrap();
    let (root, home) = workspace(dir.path());
    let t = dir.path().join("s.jsonl");
    // A round answered with no call to `AskUserQuestion` on any line, as when
    // the line that held the call was cut away.
    let round = |questions: serde_json::Value| {
        serde_json::json!({
            "type": "user", "uuid": "r", "timestamp": "2026-09-24T14:30:00Z",
            "message": {"content": [{"type": "tool_result", "tool_use_id": "ask-gone"}]},
            "toolUseResult": {
                "questions": questions,
                "answers": {"Which way?": "the long way round"},
            },
        })
        .to_string()
    };
    let whole = serde_json::json!([{
        "question": "Which way?", "header": "Way", "multiSelect": false,
        "options": [{"label": "Left", "description": "Go left."}],
    }]);
    std::fs::write(&t, format!("{SAID}\n{}\n", round(whole))).unwrap();
    capture(&root, &home, &[
        "--title",
        "Read",
        "--session",
        t.to_str().unwrap(),
    ])
    .success()
    .stdout(predicate::str::contains("1 said, 1 asked"))
    .stderr(predicate::str::contains(
        "transcript line 2 carries the result of a question the transcript does not \
         hold, read as a round by its own shape",
    ));
    let names = store(&root);
    let body = std::fs::read_to_string(root.join(".data/op-responses").join(&names[0])).unwrap();
    assert!(body.contains("> the long way round\n"), "{body}");

    // One that cannot be read as a round is said, and is not a refusal.
    let broken = serde_json::json!([{"question": "Which way?", "options": []}]);
    // Another session's file: the capture keeps its own copy of the first.
    let t = dir.path().join("s2.jsonl");
    std::fs::write(&t, format!("{SAID}\n{}\n", round(broken))).unwrap();
    let into = dir.path().join("second");
    capture(&root, &home, &[
        "--title",
        "Said",
        "--session",
        t.to_str().unwrap(),
        "--into",
        into.to_str().unwrap(),
    ])
    .success()
    .stdout(predicate::str::contains("1 said, 0 asked"))
    .stderr(predicate::str::contains(
        "transcript line 2 carries the result of a question the transcript does not \
         hold, and it could not be read as a round, so what it says is not in the capture",
    ));
    let body = std::fs::read_to_string(into.join("202609241400_said.md")).unwrap();
    assert!(!body.contains("the long way round"), "{body}");
}

#[test]
fn a_session_by_path_and_a_store_by_flag() {
    let dir = tempfile::tempdir().unwrap();
    let (root, home) = workspace(dir.path());
    let t = dir.path().join("other.jsonl");
    std::fs::write(&t, format!("{SAID}\n{MORE}\n")).unwrap();
    let into = dir.path().join("elsewhere");
    capture(&root, &home, &[
        "--title",
        "Later",
        "--session",
        t.to_str().unwrap(),
        "--since",
        "2026-09-24T14:30:00Z",
        "--into",
        into.to_str().unwrap(),
    ])
    .success();
    let body = std::fs::read_to_string(into.join("202609241500_later.md")).unwrap();
    assert!(
        body.contains("> and more") && !body.contains("hello there"),
        "{body}"
    );
    assert!(store(&root).is_empty());
}

#[test]
fn a_capture_already_there_is_never_written_over() {
    let dir = tempfile::tempdir().unwrap();
    let (root, home) = workspace(dir.path());
    let t = dir.path().join("s.jsonl");
    std::fs::write(&t, format!("{SAID}\n")).unwrap();
    let file = root.join(".data/op-responses/202609241400_same.md");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "somebody's capture\n").unwrap();
    capture(&root, &home, &[
        "--title",
        "Same",
        "--session",
        t.to_str().unwrap(),
    ])
    .failure()
    .stderr(predicate::str::contains("never written over"));
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "somebody's capture\n"
    );
}

#[test]
fn no_transcript_and_a_bad_instant_are_refused_before_anything_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let (root, home) = workspace(dir.path());
    capture(&root, &home, &["--title", "x"])
        .failure()
        .stderr(predicate::str::contains("--session"));
    capture(&root, &home, &["--title", "x", "--since", "last tuesday"])
        .failure()
        .stderr(predicate::str::contains("--since"));
    capture(&root, &home, &[])
        .failure()
        .stderr(predicate::str::contains("--title"));
    assert!(store(&root).is_empty());
}

#[test]
fn the_captures_passed_over_in_a_cut_transcript_are_said_on_stderr() {
    let dir = tempfile::tempdir().unwrap();
    let (root, home) = workspace(dir.path());
    let t = dir.path().join("s.jsonl");
    // A file that opens on the compaction boundary over a line it lacks, and a
    // capture of the session that ends on that line.
    let boundary = serde_json::json!({
        "type": "system", "subtype": "compact_boundary", "uuid": "b",
        "parentUuid": null, "logicalParentUuid": "gone",
        "timestamp": "2026-09-24T13:00:00Z", "content": "Conversation compacted",
    });
    std::fs::write(&t, format!("{boundary}\n{SAID}\n")).unwrap();
    let earlier = root.join(".data/op-responses");
    std::fs::create_dir_all(&earlier).unwrap();
    std::fs::write(
        earlier.join("202609241200_before.md"),
        "---\nwhen: 2026-09-24 12:00\nkind: unprompted\nsource: s\nthrough: gone\ntags: [chat]\n---\n\n# before\n",
    )
    .unwrap();
    capture(&root, &home, &[
        "--title",
        "After",
        "--session",
        t.to_str().unwrap(),
    ])
    .success()
    .stderr(predicate::str::contains(
        "warning: 1 earlier capture(s) of this session end before the transcript's cut and were \
         passed over; a message written twice across the cut may have been taken again",
    ));
    // The point of it: the session is captured again, the earlier capture kept.
    let names = store(&root);
    assert_eq!(names.len(), 2, "{names:?}");
    let new = names.iter().find(|n| !n.contains("before")).unwrap();
    let body = std::fs::read_to_string(earlier.join(new)).unwrap();
    assert!(body.contains("> hello there\n"), "{body}");
}

#[test]
fn a_cut_transcript_holding_a_captures_through_says_nothing_of_passed_over_captures() {
    let dir = tempfile::tempdir().unwrap();
    let (root, home) = workspace(dir.path());
    let t = dir.path().join("s.jsonl");
    // A file that opens on the compaction boundary over a line it lacks, and
    // holds the line `a` that the one capture of the session ended on.
    let boundary = serde_json::json!({
        "type": "system", "subtype": "compact_boundary", "uuid": "boundary",
        "parentUuid": null, "logicalParentUuid": "gone",
        "timestamp": "2026-09-24T13:00:00Z", "content": "Conversation compacted",
    });
    std::fs::write(&t, format!("{boundary}\n{SAID}\n{MORE}\n")).unwrap();
    let earlier = root.join(".data/op-responses");
    std::fs::create_dir_all(&earlier).unwrap();
    let capture_through = |through: &str| {
        format!(
            "---\nwhen: 2026-09-24 12:00\nkind: unprompted\nsource: s\nthrough: {through}\ntags: [chat]\n---\n\n# before\n"
        )
    };
    std::fs::write(earlier.join("202609241200_before.md"), capture_through("a")).unwrap();
    // Nothing is passed over, since the capture's end is in the file: the
    // run takes what came after it and says nothing.
    capture(&root, &home, &[
        "--title",
        "After",
        "--session",
        t.to_str().unwrap(),
    ])
    .success()
    .stdout(predicate::str::contains("1 said, 0 asked"))
    .stderr(predicate::str::is_empty());
    // The control: a second capture ending before the cut makes the same run
    // say so, so the silence above is the absence of the warning and not a
    // run that never prints one.
    std::fs::remove_file(earlier.join("202609241200_before.md")).unwrap();
    for name in store(&root) {
        std::fs::remove_file(earlier.join(name)).unwrap();
    }
    std::fs::write(earlier.join("202609241200_before.md"), capture_through("a")).unwrap();
    std::fs::write(
        earlier.join("202609241100_older.md"),
        capture_through("gone"),
    )
    .unwrap();
    capture(&root, &home, &[
        "--title",
        "Again",
        "--session",
        t.to_str().unwrap(),
    ])
    .success()
    .stderr(predicate::str::contains(
        "warning: 1 earlier capture(s) of this session end before the transcript's cut",
    ));
}

fn capture_of(t: &Path, title: &str, root: &Path, home: &Path) -> assert_cmd::assert::Assert {
    capture(root, home, &[
        "--title",
        title,
        "--session",
        t.to_str().unwrap(),
    ])
}

#[test]
fn a_transcript_that_lost_its_start_is_read_whole_from_the_capture_s_own_copy() {
    let dir = tempfile::tempdir().unwrap();
    let (root, home) = workspace(dir.path());
    let t = dir.path().join("s.jsonl");
    std::fs::write(&t, format!("{SAID}\n")).unwrap();
    capture_of(&t, "First", &root, &home)
        .success()
        .stdout(predicate::str::contains("1 said, 0 asked"));
    // The run kept a copy of the transcript, where the manifest's default says.
    let copy = root.join(".transcripts/s.jsonl");
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), format!("{SAID}\n"));
    // The harness's file loses its start, and goes on from a line over the
    // lost one.
    let over = r#"{"type":"assistant","uuid":"y","parentUuid":"a","timestamp":"2026-09-24T14:30:00Z","message":{"content":[{"type":"text","text":"reply"}]}}"#;
    std::fs::write(&t, format!("{over}\n{MORE}\n")).unwrap();
    capture_of(&t, "Second", &root, &home)
        .success()
        .stdout(predicate::str::contains("1 said, 0 asked"))
        .stderr(predicate::str::contains(
            "warning: the transcript lacks 1 line its copy holds",
        ));
    let names = store(&root);
    assert_eq!(names.len(), 2, "{names:?}");
    let body =
        std::fs::read_to_string(root.join(".data/op-responses/202609241500_second.md")).unwrap();
    assert!(
        body.contains("> and more\n") && !body.contains("hello there"),
        "{body}"
    );
    // The harness's file is left as the harness wrote it, and the copy holds
    // the whole.
    assert_eq!(
        std::fs::read_to_string(&t).unwrap(),
        format!("{over}\n{MORE}\n")
    );
    assert_eq!(
        std::fs::read_to_string(&copy).unwrap(),
        format!("{SAID}\n{over}\n{MORE}\n")
    );
    // The loss is said once: the next run, the file as it was, says nothing.
    capture_of(&t, "Third", &root, &home)
        .success()
        .stdout(predicate::str::contains("nothing in s after b"))
        .stderr(predicate::str::is_empty());
}

#[test]
fn with_no_copy_a_file_cut_on_an_agent_s_line_passes_over_the_capture_before_the_cut() {
    let dir = tempfile::tempdir().unwrap();
    let (root, home) = workspace(dir.path());
    let t = dir.path().join("s.jsonl");
    // As on a fresh machine: no copy, and the file opens on an agent's line
    // over a line it lacks, which an earlier capture ended on.
    let over = r#"{"type":"assistant","uuid":"y","parentUuid":"gone","timestamp":"2026-09-24T13:30:00Z","message":{"content":[{"type":"text","text":"reply"}]}}"#;
    std::fs::write(&t, format!("{over}\n{SAID}\n")).unwrap();
    let earlier = root.join(".data/op-responses");
    std::fs::create_dir_all(&earlier).unwrap();
    let before = |session: &str| {
        format!(
            "---\nwhen: 2026-09-24 12:00\nkind: unprompted\nsource: {session}\nthrough: gone\ntags: [chat]\n---\n\n# before\n"
        )
    };
    std::fs::write(earlier.join("202609241200_before.md"), before("s")).unwrap();
    capture_of(&t, "After", &root, &home)
        .success()
        .stdout(predicate::str::contains("1 said, 0 asked"))
        .stderr(predicate::str::contains(
            "warning: 1 earlier capture(s) of this session end before the transcript's cut",
        ));
    // The control: the same file opening on a line over nothing is whole, and
    // a capture naming a line it lacks is refused.
    let whole = over.replace(r#""parentUuid":"gone""#, r#""parentUuid":null"#);
    let other = dir.path().join("s2.jsonl");
    std::fs::write(&other, format!("{whole}\n{SAID}\n")).unwrap();
    std::fs::write(earlier.join("202609241100_older.md"), before("s2")).unwrap();
    capture_of(&other, "Whole", &root, &home)
        .failure()
        .stderr(predicate::str::contains(
            "is no line of the session's transcript",
        ));
}

#[test]
fn a_line_that_is_not_json_is_dropped_and_said_and_the_run_goes_on() {
    let dir = tempfile::tempdir().unwrap();
    let (root, home) = workspace(dir.path());
    let t = dir.path().join("s.jsonl");
    // A blank line first: the live file's line 3 is the copy's line 2, and the
    // warning counts the copy's lines and names it.
    std::fs::write(&t, format!("\n{SAID}\nnot json at all\n{MORE}\n")).unwrap();
    let copy = root.join(".transcripts/s.jsonl");
    capture_of(&t, "Damaged", &root, &home)
        .success()
        .stdout(predicate::str::contains("2 said, 0 asked"))
        .stderr(predicate::str::contains(format!(
            "warning: {}: transcript line 2 is not JSON and no object ends it: dropped its 15 \
             bytes, and what it held is not in the capture",
            copy.display()
        )));
    assert_eq!(
        std::fs::read_to_string(&copy).unwrap().lines().nth(1),
        Some("not json at all")
    );
    // Said once: the file put right by hand, the line the copy keeps is not
    // said again, though the copy holding a line the file lacks now is.
    std::fs::write(&t, format!("{SAID}\n{MORE}\n")).unwrap();
    capture_of(&t, "Again", &root, &home)
        .success()
        .stderr(predicate::str::contains("is not JSON").not())
        .stderr(predicate::str::contains("lacks 1 line its copy holds"));
    capture_of(&t, "Third", &root, &home)
        .success()
        .stderr(predicate::str::is_empty());
}

#[test]
fn the_copies_go_where_the_manifest_says_and_never_to_a_denied_place() {
    let dir = tempfile::tempdir().unwrap();
    let (root, home) = workspace(dir.path());
    let t = dir.path().join("s.jsonl");
    std::fs::write(&t, format!("{SAID}\n")).unwrap();
    std::fs::write(
        root.join("homma.toml"),
        "[workspace]\nname = \"ws\"\n\n[paths]\ntranscripts = \"kept/copies\"\n",
    )
    .unwrap();
    capture_of(&t, "x", &root, &home).success();
    assert!(root.join("kept/copies/s.jsonl").is_file());
    assert!(!root.join(".transcripts").exists());
    // A denied place refuses the run before anything is written.
    std::fs::write(
        root.join("homma.toml"),
        "deny = [{ path = \"vendored\", why = \"it is somebody else's\" }]\n\n\
         [workspace]\nname = \"ws\"\n\n[paths]\ntranscripts = \"vendored/copies\"\n",
    )
    .unwrap();
    std::fs::write(&t, format!("{SAID}\n{MORE}\n")).unwrap();
    capture_of(&t, "y", &root, &home)
        .failure()
        .stderr(predicate::str::contains("somebody else's"));
    assert!(!root.join("vendored").exists());
    assert_eq!(store(&root).len(), 1);
}
