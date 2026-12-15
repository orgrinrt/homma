//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Part 3 of a start: what the tree is given, in its order. Git is asked of every path to be
//! written, the surface is written for the bound seat, the agent files are generated, and a refusal
//! of any of them refuses the start at the surface, with every cause in the record.

mod support;

use std::path::Path;

use support::seats::{put, text};
use support::start::{
    at,
    by_hand,
    environment,
    listing,
    record,
    said,
    with_agent_classes,
    without_a_role,
};
use support::steps::{held, ran, show, step, wait, with_own};

/// A verb of the engine other than `start`, run over the fixture at `root` from its directory.
fn homma(root: &Path, args: &[&str]) -> std::process::Output {
    let mut cmd = support::bin();
    cmd.arg("--config")
        .arg(root.join("homma.toml"))
        .args(args)
        .current_dir(root);
    for (name, value) in environment(root, &[]) {
        match value {
            Some(value) => cmd.env(name, value),
            None => cmd.env_remove(name),
        };
    }
    cmd.output().unwrap()
}

/// The start fixture given two classes with an agent facet and the templates they name, committed:
/// one step of it passes only where the agent files are already written.
fn fixture() -> tempfile::TempDir {
    let d = with_own(&[step(
        "a",
        &[
            "sh",
            "-c",
            "test -f .claude/agents/coordinating.md && test -f .claude/agents/reviewing.md",
        ],
        "",
    )]);
    with_agent_classes(d.path());
    d
}

/// The causes the record holds.
fn causes(root: &Path) -> Vec<String> {
    record(root)
        .and_then(|r| r.get("causes").cloned())
        .map(|c| {
            c.as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect()
        })
        .unwrap_or_default()
}

// Mutation: a start that writes the agent files after its steps, or not at all, fails the step
// `a`, which finds no file, so `wait` does not exit 0; a start whose files differ from the
// render's fails the comparison.
#[test]
fn a_start_that_binds_writes_the_agent_files_before_any_step_runs() {
    let d = fixture();
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let same = homma(d.path(), &[
        "agents",
        "render",
        "--against",
        ".claude/agents",
    ]);
    assert_eq!(same.status.code(), Some(0), "{}", said(&same));
    assert_eq!(
        text(&same),
        "",
        "a start's files equal the render's byte for byte"
    );
}

// Mutation: agent files written only by a start that binds fail the second assertion; a start with
// no binding that writes the files of every class fails the third.
#[test]
fn a_start_that_keeps_the_binding_and_one_with_no_binding_write_them_too() {
    let d = fixture();
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let file = d.path().join(".claude/agents/reviewing.md");
    std::fs::remove_file(&file).unwrap();
    assert_eq!(at(d.path(), "resume").status.code(), Some(0));
    assert!(
        file.is_file(),
        "a start that keeps the binding writes it again"
    );
    let bare = fixture();
    without_a_role(bare.path());
    assert_eq!(by_hand(bare.path()).status.code(), Some(0));
    assert!(
        !bare.path().join(".claude/agents/coordinating.md").exists(),
        "a session with no binding is written none"
    );
    assert!(!bare.path().join(".claude/agents/reviewing.md").exists());
}

// Mutation: a start that runs the regen or sweeps the shared file changes the shared file's bytes,
// which fails the first assertion, and one that writes a wrapper makes the hooks directory, which
// fails the second.
#[test]
fn a_start_writes_no_registration_no_wrapper_and_nothing_of_the_shared_file() {
    let d = fixture();
    let shared = "{\"hooks\":{\"PreToolUse\":[{\"matcher\":\"Bash\",\"hooks\":[{\"type\":\"command\",\
                  \"command\":\"${CLAUDE_PROJECT_DIR}/.claude/hooks/acre--gate.sh\"}]}]}}\n";
    put(d.path(), ".claude/settings.json", shared);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(
        std::fs::read_to_string(d.path().join(".claude/settings.json")).unwrap(),
        shared,
        "the shared file is as it was"
    );
    assert!(
        !d.path().join(".claude/hooks").exists(),
        "no wrapper was written"
    );
}

// Mutation: a start that asks of the agent files only after the surface's write leaves the user
// settings written in the home and the local settings file in the tree, which fails the assertion
// on the home and then the one on the local file; one that does not ask refuses nothing, which
// fails the first.
#[test]
fn a_path_git_does_not_ignore_refuses_the_start_before_anything_is_written() {
    let d = fixture();
    put(
        d.path(),
        ".gitignore",
        "/.claude/settings.local.json\n/.claude/hooks/\n/homma.local.toml\n",
    );
    let home = support::surface::config(d.path());
    let home_before = listing(&home);
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(text(&out).contains(".claude/agents/"), "{}", said(&out));
    assert!(
        listing(&home) == home_before,
        "no file of the home was written"
    );
    assert!(
        !d.path().join(".claude/settings.local.json").exists(),
        "no file was written"
    );
    assert!(
        !d.path().join(".claude/agents").exists(),
        "no directory was made"
    );
    let r = record(d.path()).unwrap();
    assert_eq!(r.get("refused").and_then(|v| v.as_str()), Some("surface"));
    assert!(
        causes(d.path())
            .iter()
            .any(|c| c.contains(".claude/agents/"))
    );
    assert!(ran(d.path()).is_empty(), "no step ran");
}

// Mutation: a start that takes a generation record that does not read for a cause of a refusal at
// the surface exits 1 and leaves `held` at 2, which fails the first and the third assertion; one
// that says nothing of it fails the second.
#[test]
fn a_generation_record_that_does_not_read_refuses_no_start_and_is_begun_afresh() {
    let d = fixture();
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let file = d.path().join(".git/homma/generated.toml");
    std::fs::write(&file, "not = [toml\n").unwrap();
    let out = at(d.path(), "resume");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert!(
        text(&out).contains("generated.toml does not read"),
        "{}",
        said(&out)
    );
    let held = held(d.path());
    assert_eq!(held.status.code(), Some(0), "{}", said(&held));
    let afresh: toml::Table = std::fs::read_to_string(&file).unwrap().parse().unwrap();
    assert!(afresh.contains_key("engine"), "{afresh}");
}

// Mutation: a `wait` that does not exit 2 for a refusal at the surface fails the first assertion,
// a `held` that names no cause the second, and a `show` that lists fewer than every cause the third.
#[test]
fn a_refusal_at_the_surface_is_said_by_wait_held_and_show_with_every_cause() {
    let d = fixture();
    put(
        d.path(),
        ".gitignore",
        "/.claude/hooks/\n/homma.local.toml\n",
    );
    assert_eq!(at(d.path(), "startup").status.code(), Some(1));
    let waited = wait(d.path());
    assert_eq!(waited.status.code(), Some(2), "{}", said(&waited));
    let held = held(d.path());
    assert_eq!(held.status.code(), Some(2), "{}", said(&held));
    let line = text(&held);
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(
        line.contains("refused at the surface") && line.contains("homma start"),
        "{line}"
    );
    let all = causes(d.path());
    assert!(all.len() >= 2, "both paths are causes: {all:?}");
    assert!(line.contains(&all[0]), "held names the first cause: {line}");
    let shown = show(d.path());
    let shown = text(&shown);
    for cause in &all {
        assert!(shown.contains(cause), "show lists {cause}: {shown}");
    }
}

// Mutation: a start that keeps the binding and does not read the classes' templates leaves the start
// passing over a class naming a template no corpus holds, or two classes naming one, which fails
// the exit; one that refuses without the class's id in the cause fails the text.
#[test]
fn a_class_naming_no_template_and_two_classes_naming_one_refuse_a_start_that_keeps_the_binding() {
    for (case, from, to, cause) in [
        (
            "no template",
            "agent = \"reviewing\"",
            "agent = \"ghost\"",
            "checking",
        ),
        (
            "one template twice",
            "agent = \"reviewing\"",
            "agent = \"coordinating\"",
            "coordinating",
        ),
    ] {
        let d = fixture();
        assert_eq!(at(d.path(), "startup").status.code(), Some(0), "{case}");
        assert_eq!(wait(d.path()).status.code(), Some(0), "{case}");
        let rows = std::fs::read_to_string(d.path().join("registry/classes.toml")).unwrap();
        put(d.path(), "registry/classes.toml", &rows.replace(from, to));
        support::seats::run_git(d.path(), &["commit", "-qam", "a class changed"]);
        let out = at(d.path(), "resume");
        assert_eq!(out.status.code(), Some(1), "{case}: {}", said(&out));
        assert!(text(&out).contains(cause), "{case}: {}", said(&out));
        let r = record(d.path()).unwrap();
        assert_eq!(
            r.get("refused").and_then(|v| v.as_str()),
            Some("surface"),
            "{case}"
        );
        assert!(!causes(d.path()).is_empty(), "{case}: a cause is recorded");
    }
}

// Mutation: a start that does not say the directory it made leaves the first output without the
// line, which fails the first assertion; one that says it at every start fails the second; one that
// takes a file away without the line fails the third.
#[test]
fn a_start_says_the_agents_directory_it_made_and_the_file_it_took_away() {
    let d = with_own(&[step("a", &["true"], "")]);
    with_agent_classes(d.path());
    let first = at(d.path(), "startup");
    assert_eq!(first.status.code(), Some(0), "{}", said(&first));
    assert!(
        text(&first).contains("the agents directory was made"),
        "{}",
        said(&first)
    );
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let again = at(d.path(), "startup");
    assert!(
        !text(&again).contains("the agents directory was made"),
        "{}",
        said(&again)
    );
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let classes = d.path().join("registry/classes.toml");
    let rows = std::fs::read_to_string(&classes).unwrap();
    put(
        d.path(),
        "registry/classes.toml",
        // The seat dispatches the class that loses its facet no more, which a class cannot do.
        &rows
            .replace("agent = \"reviewing\"\n", "")
            .replace("[\"voicing\", \"checking\"]", "[\"voicing\"]"),
    );
    support::seats::run_git(d.path(), &["commit", "-qam", "a class without its facet"]);
    let after = at(d.path(), "startup");
    assert_eq!(after.status.code(), Some(0), "{}", said(&after));
    assert!(
        text(&after).contains("reviewing.md is taken away: no class names it any more"),
        "{}",
        said(&after)
    );
    assert!(!d.path().join(".claude/agents/reviewing.md").exists());
}

// Mutation: a start that lifts the refusal of a tree it does not run in, or keeps one record for
// both trees, leaves the main tree passing or its cause gone, which fails the last two assertions.
#[test]
fn a_refusal_in_one_tree_is_not_lifted_by_a_passing_start_in_another() {
    // A step that needs no file of a tree, since the clone's own tree has none written.
    let d = with_own(&[step("a", &["true"], "")]);
    with_agent_classes(d.path());
    put(
        d.path(),
        ".gitignore",
        "/.claude/hooks/\n/homma.local.toml\n",
    );
    assert_eq!(at(d.path(), "startup").status.code(), Some(1));
    // The change of the ignore file is the main tree's own, so a tree made from the committed state
    // starts with the ignore file the fixture committed.
    let parent = tempfile::tempdir().unwrap();
    let linked = parent.path().join("linked");
    support::seats::run_git(d.path(), &[
        "worktree",
        "add",
        "-q",
        "-b",
        "linked",
        linked.to_str().unwrap(),
    ]);
    let in_linked = |args: &[&str], stdin: &str| {
        support::start::run_in(d.path(), &linked, None, args, stdin, &[])
    };
    let started = in_linked(&[], "{\"source\":\"startup\"}");
    assert_eq!(started.status.code(), Some(0), "{}", said(&started));
    let waited = in_linked(&["wait"], "");
    assert_eq!(waited.status.code(), Some(0), "{}", said(&waited));
    assert_eq!(
        in_linked(&["held"], "").status.code(),
        Some(0),
        "the linked tree passes"
    );
    let main = held(d.path());
    assert_eq!(main.status.code(), Some(2), "{}", said(&main));
    assert!(
        text(&main).contains("refused at the surface"),
        "{}",
        said(&main)
    );
}

// Mutation: a passing part 3 that does not clear the mark of a refusal at the surface leaves the
// calls held after a start that keeps the binding, which fails the last assertion.
#[test]
fn a_start_that_keeps_the_binding_lifts_a_refusal_at_the_surface_once_part_3_passes() {
    let d = fixture();
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    let ignore = std::fs::read_to_string(d.path().join(".gitignore")).unwrap();
    put(
        d.path(),
        ".gitignore",
        "/.claude/hooks/\n/homma.local.toml\n",
    );
    assert_eq!(at(d.path(), "resume").status.code(), Some(1));
    assert_eq!(held(d.path()).status.code(), Some(2));
    put(d.path(), ".gitignore", &ignore);
    assert_eq!(at(d.path(), "resume").status.code(), Some(0));
    assert_eq!(held(d.path()).status.code(), Some(0));
}

// Mutation: a refusal that does not mark the record as refused at the surface leaves the calls
// passing, which fails the second assertion; a start after the repair that does not run part 3 again
// fails the later ones. The lift of the mark by a passing part 3 is not held by this test, since a
// start begins its record afresh where it binds; the test above holds it for a start that keeps the
// binding.
#[test]
fn a_start_after_the_repair_runs_part_3_again_and_ends_the_refusal() {
    let d = fixture();
    let ignore = std::fs::read_to_string(d.path().join(".gitignore")).unwrap();
    put(
        d.path(),
        ".gitignore",
        "/.claude/hooks/\n/homma.local.toml\n",
    );
    assert_eq!(at(d.path(), "startup").status.code(), Some(1));
    assert_eq!(held(d.path()).status.code(), Some(2));
    put(d.path(), ".gitignore", &ignore);
    assert_eq!(at(d.path(), "startup").status.code(), Some(0));
    assert_eq!(wait(d.path()).status.code(), Some(0));
    assert_eq!(held(d.path()).status.code(), Some(0));
    assert!(causes(d.path()).is_empty(), "the causes are cleared");
}

// Mutation: a generation that renders every file before it asks git swallows the render's error in
// the dry run, so the surface's write goes ahead and the user settings and the local settings are
// written, which fails the listing of the home and of the tree; one that does not ask of the agent
// files at all fails the cause.
#[test]
fn a_path_git_does_not_ignore_and_a_template_that_does_not_render_leave_the_tree_as_it_was() {
    leaves_the_tree_as_it_was(
        "---\nname: reviewing\ndescription: d\n---\n\nBody of {{ unclosed.\n",
    );
}

// Mutation: a generation that loads the corpus of templates before it asks git meets the template
// whose frontmatter does not read first, which the dry run swallows, so the surface's write goes
// ahead and the user settings and the local settings are written, which fails the listing of the
// home and of the tree.
#[test]
fn a_path_git_does_not_ignore_and_a_template_whose_frontmatter_does_not_read_leave_the_tree_as_it_was()
 {
    leaves_the_tree_as_it_was("A body with no frontmatter block at all.\n");
}

/// A start over the fixture whose template `reviewing` holds `template` and whose ignore file lacks
/// the agents directory: refused with the agents directory named, and nothing in the tree or the
/// generation's record written.
fn leaves_the_tree_as_it_was(template: &str) {
    let d = fixture();
    put(d.path(), ".shared/agents/reviewing.md.tmpl", template);
    put(
        d.path(),
        ".gitignore",
        "/.claude/settings.local.json\n/.claude/hooks/\n/homma.local.toml\n",
    );
    let home = support::surface::config(d.path());
    let before = (
        listing(&d.path().join(".claude")),
        listing(&d.path().join(".git/homma")),
        listing(&home),
    );
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    // What was left is asserted before the cause, so a refusal met later than the ask, after the
    // surface's write, fails on what that write left.
    assert!(
        listing(&home) == before.2,
        "no file of the home was written: {}",
        said(&out)
    );
    assert!(
        listing(&d.path().join(".claude")) == before.0,
        "no file of the tree was written: {}",
        said(&out)
    );
    assert!(
        causes(d.path())
            .iter()
            .any(|c| c.contains(".claude/agents/")),
        "{:?}",
        causes(d.path())
    );
    let after = listing(&d.path().join(".git/homma"));
    // The start's own files, its record and the tree's start lock, which it takes before part 3,
    // are not the generation's.
    let kept = |l: &[(String, Option<Vec<u8>>)]| {
        l.iter()
            .filter(|(p, _)| {
                !p.starts_with("start.toml")
                    && !p.starts_with("seat.toml")
                    && p != "start-start.lock"
            })
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(
        kept(&after),
        kept(&before.1),
        "no record of the generation was written"
    );
}

// Mutation: a start that goes on past a template that does not render exits 0, which fails the
// first assertion, and one that records no cause fails the second.
#[test]
fn a_template_that_does_not_render_refuses_the_start_with_its_cause() {
    let d = fixture();
    put(
        d.path(),
        ".shared/agents/reviewing.md.tmpl",
        "---\nname: reviewing\ndescription: d\n---\n\nBody of {{ unclosed.\n",
    );
    let out = at(d.path(), "startup");
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(
        causes(d.path()).iter().any(|c| c.contains("reviewing")),
        "{:?}",
        causes(d.path())
    );
    assert!(ran(d.path()).is_empty());
}
