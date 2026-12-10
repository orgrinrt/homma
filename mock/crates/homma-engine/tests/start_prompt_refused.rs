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

use support::seats::{TEMPLATES, put, run_git, text};
use support::start::{PROMPT_TABLE, at, prompt, record, run_in, said, without_a_role};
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
    for (rel, body) in TEMPLATES {
        put(d.path(), rel, body);
    }
    let classes = d.path().join("registry/classes.toml");
    let mut rows = std::fs::read_to_string(&classes).unwrap();
    rows.push_str(
        "\n[[seat_class]]\nid = \"voicing\"\ndescription = \"d\"\nagent = \"coordinating\"\n\n\
         [[seat_class]]\nid = \"checking\"\ndescription = \"d\"\nagent = \"reviewing\"\n",
    );
    std::fs::write(&classes, rows).unwrap();
    run_git(d.path(), &["add", ".shared", "registry"]);
    run_git(d.path(), &[
        "commit",
        "-qm",
        "two classes with an agent facet",
    ]);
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

// Mutation: a prompt that does not run part 3 again leaves the refusal in the record and starts no
// step after the repair, which fails the later assertions; one that refuses the first prompt fails
// the first.
#[test]
fn a_prompt_after_a_start_refused_before_any_prompt_runs_part_3_again() {
    let d = fixture();
    put(d.path(), ".gitignore", WITHOUT_AGENTS);
    assert_eq!(at(d.path(), "startup").status.code(), Some(1));
    let out = prompt(d.path(), "go");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(text(&out).contains(".claude/agents/"), "{}", said(&out));
    assert_eq!(held(d.path()).status.code(), Some(2));
    assert!(
        ran(d.path()).is_empty(),
        "no step started while it is refused"
    );
    put(d.path(), ".gitignore", EVERY);
    let again = prompt(d.path(), "go");
    assert_eq!(again.status.code(), Some(0), "{}", said(&again));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(
        ran(d.path()),
        ["a", "b", "c"],
        "the steps the start owed ran"
    );
    assert_eq!(held(d.path()).status.code(), Some(0), "the calls pass");
}
