//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The repositories a seat needs: a clone where a step names one and none stands, on the remote's
//! default branch with its history, the line a repository that cannot be had prints, the
//! repositories no step names cloned last, and the two lines held against the tree.

mod support;

use std::path::Path;

use support::git;
use support::repos::{
    ATTACH,
    cloned,
    fixture,
    gone,
    instance_repos,
    remote,
    repository,
    state,
    table,
};
use support::seats::{run_git, text};
use support::start::{PROMPT_TABLE, at, prompt, record, said};
use support::steps::{ran, show, step, wait};

/// A step of `id` that needs the repositories `repos` and writes `id` on a line of `ran`.
fn needs(id: &str, repos: &[&str], more: &str) -> (String, String) {
    let list: Vec<String> = repos.iter().map(|r| format!("{r:?}")).collect();
    step(
        id,
        &["sh", "-c", &format!("echo {id} >> ran")],
        &format!("repositories = [{}]\n{more}", list.join(", ")),
    )
}

/// A step of `id` that writes whether the directory `dir` holds a clone when it runs.
fn sees(id: &str, dir: &str, more: &str) -> (String, String) {
    step(
        id,
        &[
            "sh",
            "-c",
            &format!(
                "if [ -e {dir}/.git ]; then echo {id}:{dir}-present >> ran; else echo \
                 {id}:{dir}-absent >> ran; fi"
            ),
        ],
        more,
    )
}

/// The ids of `steps` as a list a class gives.
fn list(steps: &[&(String, String)]) -> String {
    let ids: Vec<String> = steps.iter().map(|(id, _)| format!("{id:?}")).collect();
    ids.join(", ")
}

/// The rows of `steps` written one after another.
fn rows(steps: &[&(String, String)]) -> String {
    steps.iter().map(|(_, row)| row.as_str()).collect()
}

/// A start of `startup` and then `wait`.
fn go(root: &Path) -> (std::process::Output, std::process::Output) {
    let started = at(root, "startup");
    let waited = wait(root);
    (started, waited)
}

/// The lines of `out` holding `part`.
fn lines_with(out: &std::process::Output, part: &str) -> Vec<String> {
    text(out)
        .lines()
        .filter(|l| l.contains(part))
        .map(str::to_string)
        .collect()
}

/// The last line git says of a clone of `from` that fails.
fn git_says_of(from: &Path) -> String {
    let into = tempfile::tempdir().unwrap();
    let out = git()
        .args(["clone", "--quiet"])
        .arg(from)
        .arg(into.path().join("x"))
        .output()
        .unwrap();
    assert!(!out.status.success(), "the clone fails");
    String::from_utf8_lossy(&out.stderr)
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap()
        .trim()
        .to_string()
}

#[test]
fn a_repository_a_step_names_is_cloned_on_the_default_branch_with_its_history_under_the_root() {
    let up = remote("thing", 3);
    let a = sees("a", "thing", "repositories = [\"lib\"]");
    let d = fixture(
        &table(),
        &format!("{}{}", repository("lib", &up.path, None), rows(&[&a])),
        &[(
            "launching",
            &format!("steps = [{}]\nreads = [\"lib\"]", list(&[&a])),
        )],
    );
    let (start, waited) = go(d.path());
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(
        state(d.path(), "thing"),
        Some((
            "trunk".to_string(),
            3,
            up.path.to_string_lossy().into_owned()
        ))
    );
    assert_eq!(
        ran(d.path()),
        ["a:thing-present"],
        "the clone stood before the step ran"
    );
}

#[test]
fn a_row_with_a_directory_has_its_clone_there_and_not_under_its_remote_s_name() {
    let up = remote("thing", 1);
    let a = needs("a", &["lib"], "");
    let d = fixture(
        &table(),
        &format!(
            "{}{}",
            repository("lib", &up.path, Some("elsewhere")),
            rows(&[&a])
        ),
        &[(
            "launching",
            &format!("steps = [{}]\nreads = [\"lib\"]", list(&[&a])),
        )],
    );
    let (_, waited) = go(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert!(d.path().join("elsewhere/.git").exists());
    assert!(!d.path().join("thing").exists());
}

#[test]
fn a_clone_of_the_row_s_remote_that_stands_is_used_and_left_as_it_is() {
    let up = remote("thing", 2);
    let a = sees("a", "thing", "repositories = [\"lib\"]");
    let d = fixture(
        &table(),
        &format!("{}{}", repository("lib", &up.path, None), rows(&[&a])),
        &[(
            "launching",
            &format!("steps = [{}]\nreads = [\"lib\"]", list(&[&a])),
        )],
    );
    cloned(d.path(), &up.path, "thing");
    run_git(&d.path().join("thing"), &[
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "local work",
    ]);
    let head = run_git(&d.path().join("thing"), &["rev-parse", "HEAD"]);
    let (_, waited) = go(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(
        run_git(&d.path().join("thing"), &["rev-parse", "HEAD"]),
        head
    );
    assert_eq!(ran(d.path()), ["a:thing-present"]);
}

/// The fixture whose step `a` needs `lib`, with `b` after `a` and `c` after nothing, and the clone
/// of `lib` left where `held` says.
fn lacking(remote_of_lib: &Path, held: impl FnOnce(&Path)) -> tempfile::TempDir {
    let a = needs("a", &["lib"], "");
    let b = needs("b", &[], "after = [\"a\"]");
    let c = needs("c", &[], "");
    let d = fixture(
        &table(),
        &format!(
            "{}{}",
            repository("lib", remote_of_lib, Some("thing")),
            rows(&[&a, &b, &c])
        ),
        &[(
            "launching",
            &format!("steps = [{}]\nreads = [\"lib\"]", list(&[&a, &b, &c])),
        )],
    );
    held(d.path());
    d
}

#[test]
fn a_directory_of_another_remote_prints_the_repository_s_line_and_leaves_its_steps_unrun() {
    let up = remote("thing", 1);
    let other = remote("other", 1);
    let d = lacking(&up.path, |root| cloned(root, &other.path, "thing"));
    let (start, waited) = go(d.path());
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    assert_eq!(waited.status.code(), Some(1), "{}", said(&waited));
    let said_of = lines_with(&waited, &up.path.to_string_lossy());
    assert_eq!(
        said_of.len(),
        1,
        "one line for the repository: {}",
        said(&waited)
    );
    for part in ["lib", "reads", ATTACH] {
        assert!(said_of[0].contains(part), "{part}: {}", said_of[0]);
    }
    assert_eq!(ran(d.path()), ["c"], "the step that needs none still runs");
    for id in ["a", "b"] {
        assert_eq!(
            support::steps::outcome(d.path(), id)
                .map(|o| o.0)
                .as_deref(),
            Some("not-run"),
            "{id}"
        );
    }
    assert_eq!(
        state(d.path(), "thing").map(|s| s.2),
        Some(other.path.to_string_lossy().into_owned()),
        "the clone of another remote is left as it is"
    );
}

#[test]
fn a_failed_clone_prints_the_repository_s_line_with_the_last_line_git_said() {
    let nowhere = gone();
    let d = lacking(&nowhere, |_| {});
    let (_, waited) = go(d.path());
    assert_eq!(waited.status.code(), Some(1), "{}", said(&waited));
    let said_of = lines_with(&waited, &nowhere.to_string_lossy());
    assert_eq!(
        said_of.len(),
        1,
        "one line for the repository: {}",
        said(&waited)
    );
    for part in ["lib", "reads", ATTACH, &git_says_of(&nowhere)] {
        assert!(said_of[0].contains(part), "{part}: {}", said_of[0]);
    }
    assert_eq!(ran(d.path()), ["c"]);
    let rec = record(d.path()).unwrap();
    let uncloned = rec.get("uncloned").and_then(|u| u.as_array()).unwrap();
    assert_eq!(uncloned.len(), 1);
    assert_eq!(uncloned[0].get("id").and_then(|i| i.as_str()), Some("lib"));
    assert!(text(&show(d.path())).contains("uncloned"));
}

#[test]
fn a_repository_no_step_names_is_cloned_after_the_steps_have_run() {
    let up = remote("thing", 1);
    let extra = remote("extra", 1);
    let a = sees("a", "extra", "repositories = [\"lib\"]");
    let z = sees("z", "extra", "after = [\"a\"]");
    let d = fixture(
        &table(),
        &format!(
            "{}{}{}",
            repository("lib", &up.path, None),
            repository("extra", &extra.path, None),
            rows(&[&a, &z])
        ),
        &[(
            "launching",
            &format!(
                "steps = [{}]\nreads = [\"lib\", \"extra\"]",
                list(&[&a, &z])
            ),
        )],
    );
    let (_, waited) = go(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(ran(d.path()), ["a:extra-absent", "z:extra-absent"]);
    assert_eq!(
        state(d.path(), "extra").map(|s| s.1),
        Some(1),
        "cloned once the steps have run"
    );
}

#[test]
fn a_seat_that_reads_a_repository_and_runs_no_step_clones_it() {
    let up = remote("thing", 1);
    let d = fixture(&table(), &repository("lib", &up.path, None), &[(
        "launching",
        "reads = [\"lib\"]",
    )]);
    let (start, waited) = go(d.path());
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(state(d.path(), "thing").map(|s| s.1), Some(1));
}

/// The table of the prompt tests with `attach`.
fn prompting() -> String {
    format!("{PROMPT_TABLE}attach = \"{ATTACH}\"\n")
}

#[test]
fn in_a_seat_giving_a_prompt_field_a_repository_no_step_names_is_cloned_after_the_second_part() {
    let extra = remote("extra", 1);
    let s1 = sees("s1", "extra", "");
    let s2 = sees("s2", "extra", "prompt = true");
    let d = fixture(
        &prompting(),
        &format!(
            "{}{}",
            repository("extra", &extra.path, None),
            rows(&[&s1, &s2])
        ),
        &[
            (
                "launching",
                &format!("steps = [{}]\nreads = [\"extra\"]", list(&[&s1, &s2])),
            ),
            ("asking", "prompt_fields = [\"ticket\"]"),
        ],
    );
    let (_, waited) = go(d.path());
    assert_eq!(waited.status.code(), Some(3), "{}", said(&waited));
    assert_eq!(ran(d.path()), ["s1:extra-absent"]);
    assert!(
        !d.path().join("extra").exists(),
        "nothing is cloned before a prompt is accepted"
    );
    let accepted = prompt(d.path(), "ticket: 7");
    assert_eq!(accepted.status.code(), Some(0), "{}", said(&accepted));
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(ran(d.path()), ["s1:extra-absent", "s2:extra-absent"]);
    assert_eq!(
        state(d.path(), "extra").map(|s| s.1),
        Some(1),
        "cloned after the second part"
    );
}

#[test]
fn in_a_seat_giving_no_prompt_field_a_repository_no_step_names_waits_for_a_step_marked_prompt() {
    let extra = remote("extra", 1);
    let s1 = sees("s1", "extra", "");
    let s2 = sees("s2", "extra", "prompt = true");
    let d = fixture(
        &prompting(),
        &format!(
            "{}{}",
            repository("extra", &extra.path, None),
            rows(&[&s1, &s2])
        ),
        &[(
            "launching",
            &format!("steps = [{}]\nreads = [\"extra\"]", list(&[&s1, &s2])),
        )],
    );
    let (_, waited) = go(d.path());
    assert_eq!(waited.status.code(), Some(3), "{}", said(&waited));
    assert_eq!(ran(d.path()), ["s1:extra-absent"]);
    assert!(
        !d.path().join("extra").exists(),
        "the step marked prompt has not run yet"
    );
    assert_eq!(prompt(d.path(), "any words").status.code(), Some(0));
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(ran(d.path()), ["s1:extra-absent", "s2:extra-absent"]);
    assert_eq!(state(d.path(), "extra").map(|s| s.1), Some(1));
}

#[test]
fn in_a_seat_giving_a_prompt_field_a_step_that_clones_waits_for_the_prompt_and_clones_after_it() {
    let up = remote("thing", 1);
    let a = sees("a", "thing", "repositories = [\"lib\"]");
    let d = fixture(
        &prompting(),
        &format!("{}{}", repository("lib", &up.path, None), rows(&[&a])),
        &[
            (
                "launching",
                &format!("steps = [{}]\nreads = [\"lib\"]", list(&[&a])),
            ),
            ("asking", "prompt_fields = [\"ticket\"]"),
        ],
    );
    let (_, waited) = go(d.path());
    assert_eq!(waited.status.code(), Some(3), "{}", said(&waited));
    assert!(!d.path().join("thing").exists());
    assert_eq!(prompt(d.path(), "ticket: 7").status.code(), Some(0));
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(ran(d.path()), ["a:thing-present"]);
}

#[test]
fn a_rewrite_of_addresses_does_not_make_a_clone_of_the_row_s_remote_a_foreign_one() {
    let up = remote("thing", 2);
    let a = sees("a", "thing", "repositories = [\"lib\"]");
    let d = fixture(
        &table(),
        &format!("{}{}", repository("lib", &up.path, None), rows(&[&a])),
        &[(
            "launching",
            &format!("steps = [{}]\nreads = [\"lib\"]", list(&[&a])),
        )],
    );
    cloned(d.path(), &up.path, "thing");
    // A rewrite of addresses configured for this clone alone: git then resolves its origin to an
    // address other than the one the clone's configuration holds.
    let prefix = format!("{}/", up.path.parent().unwrap().display());
    run_git(&d.path().join("thing"), &[
        "config",
        "url./rewritten/.insteadOf",
        &prefix,
    ]);
    let resolved = run_git(&d.path().join("thing"), &["remote", "get-url", "origin"]);
    assert!(resolved.trim().starts_with("/rewritten/"), "{resolved}");
    let (start, waited) = go(d.path());
    assert_eq!(start.status.code(), Some(0), "{}", said(&start));
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert!(
        !text(&waited).contains("holds a clone of"),
        "no line calls the clone another remote's: {}",
        said(&waited)
    );
    assert_eq!(ran(d.path()), ["a:thing-present"]);
}

#[test]
fn a_row_changed_after_the_start_changes_nothing_the_process_of_the_steps_clones() {
    let up = remote("thing", 1);
    let elsewhere = remote("other", 1);
    let a = sees("a", "thing", "repositories = [\"lib\"]");
    let d = fixture(
        &prompting(),
        &format!("{}{}", repository("lib", &up.path, None), rows(&[&a])),
        &[
            (
                "launching",
                &format!("steps = [{}]\nreads = [\"lib\"]", list(&[&a])),
            ),
            ("asking", "prompt_fields = [\"ticket\"]"),
        ],
    );
    let (_, waited) = go(d.path());
    assert_eq!(waited.status.code(), Some(3), "{}", said(&waited));
    // The row now names another remote, committed after the start bound the seat.
    support::surface::edit(
        d.path(),
        "registry/classes.toml",
        &up.path.to_string_lossy(),
        &elsewhere.path.to_string_lossy(),
    );
    run_git(d.path(), &[
        "commit",
        "-qam",
        "the row names another remote",
    ]);
    assert_eq!(prompt(d.path(), "ticket: 7").status.code(), Some(0));
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(
        state(d.path(), "thing"),
        Some((
            "trunk".to_string(),
            1,
            up.path.to_string_lossy().into_owned()
        )),
        "the clone is of the remote the record holds"
    );
    assert!(
        !d.path().join("other").exists(),
        "nothing is cloned of the remote the row names now"
    );
    assert_eq!(ran(d.path()), ["a:thing-present"]);
}

#[test]
fn a_step_with_repositories_waits_for_the_prompt_where_its_clone_already_stands() {
    let up = remote("thing", 1);
    let a = needs("a", &["lib"], "");
    let d = fixture(
        &prompting(),
        &format!("{}{}", repository("lib", &up.path, None), rows(&[&a])),
        &[
            (
                "launching",
                &format!("steps = [{}]\nreads = [\"lib\"]", list(&[&a])),
            ),
            ("asking", "prompt_fields = [\"ticket\"]"),
        ],
    );
    cloned(d.path(), &up.path, "thing");
    let (_, waited) = go(d.path());
    assert_eq!(waited.status.code(), Some(3), "{}", said(&waited));
    assert!(
        ran(d.path()).is_empty(),
        "the step waits whether a clone stands or not"
    );
    assert_eq!(prompt(d.path(), "ticket: 7").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(ran(d.path()), ["a"]);
}

#[test]
fn a_prompt_that_is_accepted_clones_for_a_seat_that_runs_no_step() {
    let up = remote("thing", 1);
    let d = fixture(&prompting(), &repository("lib", &up.path, None), &[
        ("launching", "reads = [\"lib\"]"),
        ("asking", "prompt_fields = [\"ticket\"]"),
    ]);
    let (_, waited) = go(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert!(!d.path().join("thing").exists());
    assert_eq!(prompt(d.path(), "ticket: 7").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(state(d.path(), "thing").map(|s| s.1), Some(1));
}

#[test]
fn a_repository_one_class_reads_and_another_pushes_to_is_named_as_pushed() {
    let (nowhere, also) = (
        gone(),
        std::env::temp_dir().join("another-remote-not-there.git"),
    );
    let d = fixture(
        &table(),
        &format!(
            "{}{}",
            repository("lib", &nowhere, None),
            repository("ro", &also, None)
        ),
        &[("reading2", "reads = [\"lib\", \"ro\"]"), ("pushing", "pushes = [\"lib\"]")],
    );
    let (_, waited) = go(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    let lib = lines_with(&waited, &nowhere.to_string_lossy());
    let ro = lines_with(&waited, &also.to_string_lossy());
    assert_eq!((lib.len(), ro.len()), (1, 1), "{}", said(&waited));
    assert!(
        lib[0].contains("pushes") && !lib[0].contains("reads"),
        "{}",
        lib[0]
    );
    assert!(
        ro[0].contains("reads") && !ro[0].contains("pushes"),
        "{}",
        ro[0]
    );
    let rec = record(d.path()).unwrap();
    let ids = |key: &str| -> Vec<String> {
        rec.get(key)
            .and_then(|v| v.as_array())
            .map(|v| v.iter().map(|i| i.as_str().unwrap().to_string()).collect())
            .unwrap_or_default()
    };
    assert_eq!(ids("pushes"), ["lib"]);
    assert!(ids("reads").contains(&"lib".to_string()) && ids("reads").contains(&"ro".to_string()));
}

/// The fixture whose seat reads `lib`, which a step names and has a clone, and `lost`, which none
/// names and which cannot be had.
fn closing() -> (tempfile::TempDir, support::repos::Remote) {
    let up = remote("thing", 1);
    let a = needs("a", &["lib"], "");
    let d = fixture(
        &table(),
        &format!(
            "{}{}{}",
            repository("lib", &up.path, None),
            repository("lost", &gone(), None),
            rows(&[&a])
        ),
        &[(
            "launching",
            &format!("steps = [{}]\nreads = [\"lib\", \"lost\"]", list(&[&a])),
        )],
    );
    (d, up)
}

#[test]
fn the_two_closing_lines_are_held_against_the_tree_each_once() {
    let (d, _up) = closing();
    // A clone of the clone's own file, and another no list names.
    let mine = remote("mine", 1);
    cloned(d.path(), &mine.path, "mine");
    instance_repos(d.path(), &["mine"]);
    run_git(d.path(), &["init", "-q", "stray"]);
    let (_, waited) = go(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    let missing = lines_with(
        &waited,
        "the repositories the seat needs that still have no clone",
    );
    assert_eq!(missing.len(), 1, "{}", said(&waited));
    assert!(
        missing[0].contains("lost") && !missing[0].contains("lib"),
        "{}",
        missing[0]
    );
    let strays = lines_with(&waited, "the clones under the root that neither");
    assert_eq!(strays.len(), 1, "{}", said(&waited));
    assert!(strays[0].contains("stray"), "{}", strays[0]);
    for named in ["mine", "thing", "lost"] {
        assert!(!strays[0].contains(named), "{named}: {}", strays[0]);
    }
    assert!(
        d.path().join("stray/.git").exists(),
        "a clone nothing names is left as it is"
    );
}

#[test]
fn no_closing_line_is_printed_where_every_repository_has_its_clone_and_no_other_clone_stands() {
    let up = remote("thing", 1);
    let a = needs("a", &["lib"], "");
    let d = fixture(
        &table(),
        &format!("{}{}", repository("lib", &up.path, None), rows(&[&a])),
        &[(
            "launching",
            &format!("steps = [{}]\nreads = [\"lib\"]", list(&[&a])),
        )],
    );
    let (_, waited) = go(d.path());
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(text(&waited), "", "nothing owed, nothing printed");
}
