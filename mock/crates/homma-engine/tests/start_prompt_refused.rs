//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start prompt` where part 3 of a start is refused at the surface: a prompt is never
//! refused for it, since a refused prompt never reaches the session's agent. A prompt that binds and
//! meets the refusal, and a prompt after a start refused before any prompt, are accepted with the
//! part's lines and no step started, and a prompt after the repair runs part 3 again and starts
//! the steps.

mod support;

use std::path::Path;

use support::seats::{put, run_git, text};
use support::start::{
    PROMPT_TABLE,
    at,
    flag,
    prompt,
    record,
    run_in,
    said,
    with_agent_classes,
    without_a_role,
};
use support::steps::{ROLE, held, marks, ran, wait, with_steps};

/// The ignore file that leaves the agents directory out.
const WITHOUT_AGENTS: &str = "/.claude/settings.local.json\n/.claude/hooks/\n/homma.local.toml\n";

/// The ignore file of every fixture that names every path.
const EVERY: &str =
    "/.claude/settings.local.json\n/.claude/agents/\n/.claude/hooks/\n/homma.local.toml\n";

/// The prompt fixture with two classes holding an agent facet and their templates, committed.
fn fixture() -> tempfile::TempDir {
    let d = with_steps(
        PROMPT_TABLE,
        &[marks("a", ""), marks("b", "prompt = true"), marks("c", "after = [\"b\"]")],
        &[],
    );
    with_agent_classes(d.path());
    d
}

/// The cause lines the record holds.
fn refused_at_the_surface(root: &Path) -> bool {
    record(root).and_then(|r| {
        r.get("refused")
            .and_then(|v| v.as_str().map(str::to_string))
    }) == Some("surface".to_string())
}

// Mutation: a prompt that binds and is refused for the surface exits 2 or 1, which fails the exit;
// one that goes on and starts the steps fails the step assertion.
#[test]
fn a_prompt_that_binds_and_meets_a_refusal_is_accepted_with_the_lines_and_no_step() {
    let d = fixture();
    without_a_role(d.path());
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    put(d.path(), ".gitignore", WITHOUT_AGENTS);
    let out = prompt(d.path(), "role: builder");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(
        text(&out).contains(".claude/agents/"),
        "the part's lines are printed: {}",
        said(&out)
    );
    assert!(refused_at_the_surface(d.path()));
    assert_eq!(held(d.path()).status.code(), Some(2), "the calls are held");
    assert!(ran(d.path()).is_empty(), "no step was started");
}

// Mutation: a role written into a clone's own file that git does not ignore changes the file, which
// fails the third assertion; one that refuses the prompt for it fails the first; one that binds
// nothing fails the second.
#[test]
fn a_role_a_prompt_names_is_bound_as_the_option_where_the_clones_own_file_is_not_ignored() {
    let d = fixture();
    without_a_role(d.path());
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    support::start::own_file(d.path());
    put(
        d.path(),
        ".gitignore",
        "/.claude/settings.local.json\n/.claude/agents/\n/.claude/hooks/\n",
    );
    let out = prompt(d.path(), "role: builder");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(
        support::start::bound(d.path()),
        "the role is bound as the option"
    );
    assert!(
        text(&out).contains("not ignored"),
        "the line says the file is not ignored: {}",
        said(&out)
    );
    assert_eq!(
        support::start::local_role(d.path()),
        None,
        "nothing was written"
    );
}

// Mutation: a part 3 that does not compare the digest of the binding record with the one the start
// record names lays the other tree's seat after the repair, and the calls pass, which fails the last
// two assertions; one that refuses the prompt fails the first.
#[test]
fn a_binding_changed_since_the_bind_refuses_part_3_at_the_next_prompt() {
    let d = fixture();
    put(d.path(), ".gitignore", WITHOUT_AGENTS);
    assert_eq!(at(d.path(), "startup").status.code(), Some(1));
    let parent = tempfile::tempdir().unwrap();
    let linked = parent.path().join("linked");
    run_git(d.path(), &[
        "worktree",
        "add",
        "-q",
        "-b",
        "linked",
        linked.to_str().unwrap(),
    ]);
    // Another tree of the clone binds the other role while this tree's start stands refused.
    let other = run_in(d.path(), &linked, None, &[], "{\"source\":\"startup\"}", &[
        (ROLE, "reviewer"),
    ]);
    assert_ne!(other.status.code(), Some(1), "{}", said(&other));
    put(d.path(), ".gitignore", EVERY);
    let out = prompt(d.path(), "go");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(
        text(&out).contains("bound again elsewhere"),
        "{}",
        said(&out)
    );
    assert_eq!(held(d.path()).status.code(), Some(2), "the calls stay held");
    assert!(refused_at_the_surface(d.path()));
}

// Mutation: a prompt that leaves its acceptance unrecorded where part 3 is refused again runs part 3
// once more at the next prompt and starts the steps there, which fails the later assertions; one
// that refuses the first prompt fails the exit of it.
#[test]
fn a_prompt_that_meets_the_refusal_again_is_accepted_and_the_repair_is_a_start() {
    let d = fixture();
    put(d.path(), ".gitignore", WITHOUT_AGENTS);
    assert_eq!(at(d.path(), "startup").status.code(), Some(1));
    let out = prompt(d.path(), "go");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(text(&out).contains(".claude/agents/"), "{}", said(&out));
    assert!(
        flag(d.path(), "accepted"),
        "the record says it was accepted"
    );
    assert_eq!(held(d.path()).status.code(), Some(2));
    assert!(
        ran(d.path()).is_empty(),
        "no step started while it is refused"
    );
    put(d.path(), ".gitignore", EVERY);
    let later = prompt(d.path(), "go");
    assert_eq!(later.status.code(), Some(0), "{}", said(&later));
    assert!(text(&later).is_empty(), "{}", said(&later));
    assert!(ran(d.path()).is_empty(), "a later prompt starts no step");
    assert_eq!(held(d.path()).status.code(), Some(2), "the calls stay held");
    // The repair is `homma start`, after which the next prompt is the first prompt of that start.
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(
        wait(d.path()).status.code(),
        Some(3),
        "a step waits on a prompt"
    );
    assert_eq!(ran(d.path()), ["a"]);
    let first = prompt(d.path(), "go");
    assert_eq!(first.status.code(), Some(0), "{}", said(&first));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(
        ran(d.path()),
        ["a", "b", "c"],
        "the steps the start owed ran"
    );
    assert_eq!(held(d.path()).status.code(), Some(0), "the calls pass");
}

// Mutation: a later prompt that is read for the seat's fields again is refused for the field it
// lacks with exit 2, which fails the first assertion; one that runs part 3 again starts the steps
// in the middle of the work, which fails the second.
#[test]
fn a_later_work_prompt_with_no_fields_exits_0_with_no_step_started() {
    let d = fixture();
    support::start::asks(d.path(), &["ticket"]);
    put(d.path(), ".gitignore", WITHOUT_AGENTS);
    assert_eq!(at(d.path(), "startup").status.code(), Some(1));
    let first = prompt(d.path(), "ticket: 7");
    assert_eq!(first.status.code(), Some(0), "{}", said(&first));
    assert!(refused_at_the_surface(d.path()));
    put(d.path(), ".gitignore", EVERY);
    let later = prompt(d.path(), "just some work, no fields");
    assert_eq!(later.status.code(), Some(0), "{}", said(&later));
    assert!(text(&later).is_empty(), "{}", said(&later));
    assert!(ran(d.path()).is_empty(), "no step was started");
    assert!(refused_at_the_surface(d.path()), "the record is as it was");
}
