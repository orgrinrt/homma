//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start rehearse` without planting: the session's id against the record's, the answer of
//! `held`, the steps of the record, the surface check in the call's environment against the record's
//! list, the agents directory, and the check rows run again under the clone's run lock. Every
//! rehearsal here runs over a fixture committed in a temporary directory, with a home of its own.

#![cfg(target_os = "linux")]

mod support;

use std::path::Path;

use support::handing::{TAKES, filed, seed_filed, took_ids, with_file};
use support::runs::{hold, lock_files};
use support::seats::text;
use support::start::{TABLE, UNSET, listing, run, said, with_agent_classes};
use support::steps::{check_row, step, wait, with_steps};
use support::surface::config;

/// The keys that name the session's field in the payload and its variable in the environment.
const KEYS: &str = "session_field = \"session_id\"\nsession_variable = \"FIXTURE_SESSION\"\n";

/// A fixture over the plain table with the session keys, whose seat runs `steps`.
fn fixture(steps: &[(String, String)]) -> tempfile::TempDir {
    with_steps(&format!("{TABLE}{KEYS}"), steps, &[])
}

/// The check row `id` whose check is `body` handed to `sh -c`.
fn row(id: &str, body: &str) -> (String, String) {
    check_row(id, &["sh", "-c", body], "")
}

/// A start of `source` for the session `id`, and the wait for its steps, which must end with `code`.
fn started(root: &Path, id: &str, code: i32) {
    let payload = format!("{{\"source\":\"startup\",\"session_id\":\"{id}\"}}");
    let out = run(root, &[], &payload, &[("FIXTURE_REGION", "north")]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let waited = wait(root);
    assert_eq!(waited.status.code(), Some(code), "{}", said(&waited));
}

/// `homma start rehearse` in the environment of session `id` and the region `north`, with `more`.
fn rehearse(root: &Path, id: &str, more: &[(&str, &str)]) -> std::process::Output {
    let mut vars = vec![("FIXTURE_SESSION", id), ("FIXTURE_REGION", "north")];
    vars.extend_from_slice(more);
    run(root, &["rehearse"], "", &vars)
}

/// The lines the rehearsal's file holds.
fn file_lines(root: &Path) -> Vec<String> {
    std::fs::read_to_string(root.join(".git/homma/start-rehearsal.txt"))
        .map(|t| t.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

#[test]
fn a_rehearsal_over_a_start_that_passed_in_this_session_names_nothing_and_exits_0() {
    // Mutation: any area naming a fault of a start that passed, which prints a line or exits 1; a
    // session compared with its own variable name instead of the key's value.
    let d = fixture(&[step("a", &["true"], "")]);
    started(d.path(), "s-1", 0);
    let out = rehearse(d.path(), "s-1", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(
        passed_only(&out),
        ["a"],
        "names nothing but the step it passed"
    );
    assert_eq!(file_lines(d.path()).len(), 1);
}

/// The steps a rehearsal said passed, where every line it printed is the third area's line of a
/// step that passed, which names no fault.
fn passed_only(out: &std::process::Output) -> Vec<String> {
    text(out)
        .lines()
        .map(|l| {
            let id = l
                .strip_prefix("the step `")
                .and_then(|r| r.split_once("` passed: "))
                .map(|(id, _)| id.to_string());
            id.unwrap_or_else(|| panic!("a line that is no passed step's: {l}"))
        })
        .collect()
}

#[test]
fn a_rehearsal_in_another_session_or_with_none_names_the_session() {
    // Mutation: the variable not read, or an unset one taken for equal, or two ids that differ taken
    // for equal; each leaves a case below with exit 0.
    let d = fixture(&[step("a", &["true"], "")]);
    started(d.path(), "s-1", 0);
    for vars in [("FIXTURE_SESSION", "s-2"), ("FIXTURE_SESSION", UNSET)] {
        let out = run(d.path(), &["rehearse"], "", &[
            vars,
            ("FIXTURE_REGION", "north"),
        ]);
        assert_eq!(out.status.code(), Some(1), "{}", said(&out));
        assert!(
            text(&out).contains("no start of this tree ran for this session"),
            "{}",
            said(&out)
        );
    }
}

#[test]
fn a_rehearsal_with_the_session_field_unset_says_so_once_and_checks_no_session() {
    // Mutation: a session compared with no field named, which names the session in a seat that holds
    // none of its ids; or the line said more than once.
    let d = with_steps(TABLE, &[step("a", &["true"], "")], &[]);
    started(d.path(), "s-1", 0);
    let out = rehearse(d.path(), "other", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let said_once = text(&out)
        .lines()
        .filter(|l| l.contains("`[start] session_field` is unset"))
        .count();
    assert_eq!(said_once, 1, "{}", said(&out));
}

#[test]
fn a_rehearsal_names_a_step_failed_and_the_line_of_held() {
    // Mutation: the record's steps not read, or `held`'s answer left out; each leaves one of the two
    // lines below missing.
    let d = fixture(&[step("f", &["false"], "")]);
    started(d.path(), "s-1", 1);
    let out = rehearse(d.path(), "s-1", &[]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    let shown = text(&out);
    assert!(shown.contains("the step `f` failed"), "{}", said(&out));
    assert!(
        shown.contains("the calls are held: the step `f` failed"),
        "{}",
        said(&out)
    );
}

#[test]
fn a_rehearsal_names_a_drift_the_start_did_not_list_and_not_one_it_did() {
    // Mutation: the check run with the start's own environment, which finds nothing from a call; or
    // every drift named whether the record lists it or not, which names the second case.
    let d = fixture(&[step("a", &["true"], "")]);
    started(d.path(), "s-1", 0);
    let out = rehearse(d.path(), "s-1", &[("FIXTURE_REGION", "south")]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(
        text(&out).contains("`drift:FIXTURE_REGION:env_dialog`"),
        "{}",
        said(&out)
    );
    // A start that saw the same drift lists it, and the rehearsal then names nothing of it.
    let payload = "{\"source\":\"resume\",\"session_id\":\"s-1\"}";
    let again = run(d.path(), &[], payload, &[("FIXTURE_REGION", "south")]);
    assert_eq!(again.status.code(), Some(0), "{}", said(&again));
    let out = rehearse(d.path(), "s-1", &[("FIXTURE_REGION", "south")]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(passed_only(&out), ["a"], "{}", said(&out));
}

#[test]
fn a_rehearsal_names_an_agent_file_taken_out_after_the_start_missing() {
    // Mutation: the agents directory not compared, so no line; or the file named with another word.
    let d = fixture(&[step("a", &["true"], "")]);
    with_agent_classes(d.path());
    started(d.path(), "s-1", 0);
    let agents = d.path().join(".claude/agents");
    let name = std::fs::read_dir(&agents)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .find(|n| n.ends_with(".md"))
        .expect("the start wrote an agent file");
    std::fs::remove_file(agents.join(&name)).unwrap();
    let out = rehearse(d.path(), "s-1", &[]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(
        text(&out).lines().any(|l| l == format!("{name} missing")),
        "{}",
        said(&out)
    );
}

#[test]
fn a_rehearsal_names_a_check_row_failing_from_its_process_and_that_the_start_recorded_it_current() {
    // Mutation: the check rows not run again, so no line; the record's word of what it recorded left
    // out of the line; a check row that passes named.
    let d = fixture(&[row("c", "test -e ok"), row("p", "true")]);
    std::fs::write(d.path().join("ok"), "").unwrap();
    started(d.path(), "s-1", 0);
    std::fs::remove_file(d.path().join("ok")).unwrap();
    let out = rehearse(d.path(), "s-1", &[]);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    let shown = text(&out);
    assert!(
        shown.contains(
            "the check of the step `c` fails from this call, and the start recorded it current"
        ),
        "{}",
        said(&out)
    );
    assert!(
        !shown.contains("the check of the step `p`"),
        "{}",
        said(&out)
    );
}

#[test]
fn a_rehearsal_with_the_clones_run_lock_held_runs_no_check_and_says_so() {
    // Mutation: the lock waited for or not taken at all, which runs the check and leaves a line in
    // `ran`, or the lock taken over a holder.
    let d = fixture(&[row("c", "echo r >> ran; true")]);
    started(d.path(), "s-1", 0);
    let before = std::fs::read_to_string(d.path().join("ran")).unwrap();
    let _held = hold(&lock_files(d.path())[3]);
    let out = rehearse(d.path(), "s-1", &[]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(
        text(&out).contains("holds the clone's run lock, so no check was run"),
        "{}",
        said(&out)
    );
    assert_eq!(
        std::fs::read_to_string(d.path().join("ran")).unwrap(),
        before
    );
}

#[test]
fn a_rehearsal_writes_its_file_show_prints_it_and_the_tree_and_settings_stay_as_they_were() {
    // Mutation: the file not written or not made new at each run, `show` not printing it, or the
    // rehearsal writing a file of the tree, its home or its settings beside it.
    let d = fixture(&[step("f", &["false"], "")]);
    started(d.path(), "s-1", 1);
    let outside = |root: &Path| -> Vec<(String, Option<Vec<u8>>)> {
        listing(root)
            .into_iter()
            .filter(|(path, _)| !path.starts_with(".git"))
            .collect()
    };
    // The start's own files, which the rehearsal's file is the one addition to.
    let own = |root: &Path| -> Vec<(String, Option<Vec<u8>>)> {
        listing(&root.join(".git/homma"))
            .into_iter()
            .filter(|(path, _)| path != "start-rehearsal.txt")
            .collect()
    };
    assert!(
        !own(d.path()).is_empty() && !listing(&config(d.path())).is_empty(),
        "the comparison holds files of the start and of the configuration directory"
    );
    let before = (outside(d.path()), listing(&config(d.path())), own(d.path()));
    let first = rehearse(d.path(), "s-1", &[]);
    assert_eq!(first.status.code(), Some(1), "{}", said(&first));
    assert_eq!(file_lines(d.path()).len(), text(&first).lines().count());
    // The file is made new: a rehearsal that names less leaves less.
    let second = rehearse(d.path(), "s-1", &[]);
    assert_eq!(file_lines(d.path()).len(), text(&second).lines().count());
    let shown = run(d.path(), &["show"], "", &[]);
    assert!(
        text(&shown).contains("# the step `f` failed"),
        "{}",
        said(&shown)
    );
    assert_eq!(
        (outside(d.path()), listing(&config(d.path())), own(d.path())),
        before
    );
}

#[test]
fn a_rehearsal_over_a_tree_with_no_start_record_exits_2() {
    // Mutation: a missing record read as an empty one, which names the session and exits 1.
    let d = fixture(&[step("a", &["true"], "")]);
    let out = rehearse(d.path(), "s-1", &[]);
    assert_eq!(out.status.code(), Some(2), "{}", said(&out));
    assert!(text(&out).contains("no start ran"), "{}", said(&out));
}

/// A fixture whose start wrote the agent files and handed a kind of a file, and whose agents
/// directory is then taken out, so the classes give files where the tree has none.
fn without_the_agents_directory() -> tempfile::TempDir {
    let d = with_file(&[step("a", &["true"], "")], KEYS, TAKES);
    with_agent_classes(d.path());
    started(d.path(), "s-1", 0);
    std::fs::remove_dir_all(d.path().join(".claude/agents")).unwrap();
    seed_filed(d.path(), &["rehearsal:agents:reviewing.md"]);
    d
}

#[test]
fn a_rehearsal_without_the_agents_directory_or_with_rows_that_do_not_read_names_its_own_kind() {
    // Mutation: the agents area counted as checked where the directory is missing or the rows do
    // not read, which takes the kind of a file out of the file of ids handed.
    let d = without_the_agents_directory();
    assert_eq!(rehearse(d.path(), "s-1", &[]).status.code(), Some(1));
    let kept = filed(d.path());
    assert!(
        kept.contains(&"rehearsal:agents:directory".to_string()),
        "{kept:?}"
    );
    assert!(
        kept.contains(&"rehearsal:agents:reviewing.md".to_string()),
        "{kept:?}"
    );
    let d = without_the_agents_directory();
    std::fs::write(d.path().join("registry/classes.toml"), "[[seat_class\n").unwrap();
    assert_eq!(rehearse(d.path(), "s-1", &[]).status.code(), Some(1));
    let kept = filed(d.path());
    assert!(
        kept.contains(&"rehearsal:agents:rows".to_string()),
        "{kept:?}"
    );
    assert!(
        kept.contains(&"rehearsal:agents:reviewing.md".to_string()),
        "{kept:?}"
    );
}

#[test]
fn a_rehearsal_of_a_session_with_no_binding_lacks_no_agent_file() {
    // Mutation: the files of every class compared for a session with no binding names the missing
    // directory and each file, though no seat is given any.
    let d = without_the_agents_directory();
    std::fs::remove_file(d.path().join(".git/homma/seat.toml")).unwrap();
    let out = rehearse(d.path(), "s-1", &[]);
    assert!(
        !text(&out).contains("agents"),
        "no file is lacked where none is given: {}",
        said(&out)
    );
    // The area passed, so the kind the fixture seeded as handed is taken out of the file of ids.
    assert!(
        !filed(d.path())
            .iter()
            .any(|id| id == "rehearsal:agents:reviewing.md"),
        "{:?}",
        filed(d.path())
    );
}

#[test]
fn a_rehearsal_hands_a_fault_on_once_by_its_kind_and_again_after_the_kind_passed() {
    // Mutation: a kind handed at every rehearsal, a kind handed with no `rehearsal:` lead, or a kind
    // that passed not taken out of the file of ids handed.
    let d = with_file(&[step("a", &["true"], "")], KEYS, TAKES);
    started(d.path(), "s-1", 0);
    let own = |root: &Path| -> Vec<String> {
        took_ids(root)
            .into_iter()
            .filter(|id| id.starts_with("rehearsal:"))
            .collect()
    };
    assert_eq!(rehearse(d.path(), "s-2", &[]).status.code(), Some(1));
    assert_eq!(rehearse(d.path(), "s-2", &[]).status.code(), Some(1));
    assert_eq!(own(d.path()), ["rehearsal:session"]);
    assert_eq!(rehearse(d.path(), "s-1", &[]).status.code(), Some(0));
    assert!(
        !filed(d.path()).iter().any(|id| id == "rehearsal:session"),
        "{:?}",
        filed(d.path())
    );
    assert_eq!(rehearse(d.path(), "s-2", &[]).status.code(), Some(1));
    assert_eq!(own(d.path()), ["rehearsal:session", "rehearsal:session"]);
}
