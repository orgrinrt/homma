//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What each line reads as: the command it runs and what that command holds, read by the reader the
//! engine reads it with.

use std::path::Path;

use super::recording::{Seen, Stopped, ran, read, refusal};
use super::*;

// Mutation: the version taken from the crate whatever the build named, or an empty revision printed as
// the version, fails one of the three.
#[test]
fn the_version_is_the_named_revision_else_the_crates() {
    assert_eq!(version_of(Some("v0.3.1")), "v0.3.1");
    assert_eq!(version_of(None), env!("CARGO_PKG_VERSION"));
    assert_eq!(version_of(Some("")), env!("CARGO_PKG_VERSION"));
}

#[test]
fn parse_slug_happy_path() {
    let (o, n) = forge::parse_slug("woodland/homma").unwrap();
    assert_eq!(o, "woodland");
    assert_eq!(n, "homma");
}

#[test]
fn parse_slug_empty_fails() {
    assert!(matches!(
        forge::parse_slug(""),
        Err(forge::SlugError::Empty)
    ));
}

#[test]
fn parse_slug_no_separator_fails() {
    assert!(matches!(
        forge::parse_slug("homma"),
        Err(forge::SlugError::Missing)
    ));
}

#[test]
fn parse_slug_three_parts_fails() {
    assert!(matches!(
        forge::parse_slug("a/b/c"),
        Err(forge::SlugError::TooManyParts)
    ));
}

#[test]
fn parse_slug_trailing_slash_fails() {
    assert!(matches!(
        forge::parse_slug("a/"),
        Err(forge::SlugError::Missing)
    ));
}

#[test]
fn parse_slug_leading_slash_fails() {
    assert!(matches!(
        forge::parse_slug("/a"),
        Err(forge::SlugError::Empty)
    ));
}

#[test]
fn the_gate_under_the_hook_takes_gits_remote_name_and_url_as_trailing_arguments() {
    // git runs `pre-push <remote name> <remote url>`, and the hook passes both on; neither is a repo
    // and neither is an error
    let seen = ran(&["release", "gate", "--hook", "origin", "git@github.com:woodland/notch.git"]);
    assert_eq!(seen.ran, "release gate");
    assert!(seen.on("hook"));
    assert_eq!(seen.one("repo"), Some("origin"));
    assert_eq!(seen.all("git-arg"), ["git@github.com:woodland/notch.git"]);
    // and without the hook a bare name is still the repo
    let seen = ran(&["release", "gate", "x"]);
    assert_eq!(seen.one("repo"), Some("x"));
    assert!(!seen.on("hook"));
}

#[test]
fn a_line_of_one_word_runs_that_command_with_nothing_given() {
    let seen = ran(&["status"]);
    assert_eq!(seen.ran, "status");
    assert!(!seen.on("full"));
    assert_eq!(seen.globals.output, OutputFormat::Human);
    assert_eq!(seen.globals.verbosity, 0);
}

// Mutation: a line that runs the command it asks the screen of, or stops with another's.
#[test]
fn a_line_that_asks_for_help_stops_with_the_screen_of_the_command_it_reached() {
    for (line, trail) in [
        (&["--help"][..], &["homma"][..]),
        (&["org", "-h"], &["org", "homma"]),
        (&["org", "list", "--help"], &["list", "org", "homma"]),
    ] {
        let Err(Stopped::Help(help)) = read(line) else {
            panic!("{line:?} did not stop for help");
        };
        let names: Vec<&str> = help.trail.iter().copied().collect();
        assert_eq!(names, trail, "{line:?}");
    }
}

#[test]
fn status_full_is_off_unless_asked_for() {
    // The default is what nearly every invocation gets, and the whole point of the default is that a
    // healthy workspace stays short.
    assert!(ran(&["status", "--full"]).on("full"));
}

#[test]
fn the_roots_flags_are_read_before_the_command() {
    let seen = ran(&["-vv", "--output", "json", "-c", "alt.toml", "verify"]);
    assert_eq!(seen.ran, "verify");
    assert_eq!(seen.globals.verbosity, 2);
    assert_eq!(seen.globals.output, OutputFormat::Json);
    assert_eq!(seen.globals.config.as_deref(), Some(Path::new("alt.toml")));
    assert!(!seen.on("forge"));
}

#[test]
fn the_roots_flags_are_read_after_the_command_too() {
    let seen = ran(&["org", "list", "--dir", "w", "--output=json", "-v", "--verbose"]);
    assert_eq!(seen.ran, "org list");
    assert_eq!(seen.globals.dir.as_deref(), Some(Path::new("w")));
    assert_eq!(seen.globals.output, OutputFormat::Json);
    assert_eq!(seen.globals.verbosity, 2);
}

#[test]
fn forge_show_takes_a_profile_and_a_slug() {
    let seen = ran(&["forge", "show", "github", "woodland/homma"]);
    assert_eq!(seen.ran, "forge show");
    assert_eq!(seen.one("forge"), Some("github"));
    assert_eq!(seen.one("slug"), Some("woodland/homma"));
}

#[test]
fn repo_config_check_over_every_repo() {
    let seen = ran(&["repo", "config", "check"]);
    assert_eq!(seen.ran, "repo config check");
    assert_eq!(
        seen.one("repo"),
        None,
        "no --repo must mean every member, not none"
    );
}

#[test]
fn repo_config_check_for_one_repo() {
    // The form the commit gate runs, so it is worth pinning by name.
    let seen = ran(&["repo", "config", "check", "--repo", "acre"]);
    assert_eq!(seen.one("repo"), Some("acre"));
}

#[test]
fn repo_config_init() {
    // The form a refusal names as the fix. If this stops reading, the message tells somebody to run
    // something that does not work.
    let seen = ran(&["repo", "config", "init", "--repo", "acre"]);
    assert_eq!(seen.ran, "repo config init");
    assert_eq!(seen.one("repo"), Some("acre"));
}

#[test]
fn a_config_verb_that_does_not_exist_is_refused() {
    // The control on the three above: a pass there could otherwise be the reader taking anything
    // after `config`.
    let line = refusal(&["repo", "config", "place"]);
    assert!(line.starts_with("homma: no command `place`"), "{line}");
    // The group named bare runs, and what runs it prints its screen.
    assert_eq!(ran(&["repo", "config"]).ran, "repo config");
}

#[test]
fn migrate_takes_a_repo_and_a_target() {
    let seen = ran(&["migrate", "notch", "--to", "codeberg"]);
    assert_eq!(seen.ran, "migrate");
    assert_eq!(seen.one("repo"), Some("notch"));
    assert_eq!(seen.one("to"), Some("codeberg"));
    assert_eq!(seen.one("to-owner"), None);
    assert!(!seen.on("to-org"));
    assert_eq!(seen.one("source"), None);
    assert!(!seen.on("dry-run"));
}

#[test]
fn migrate_takes_its_overrides() {
    let seen = ran(&[
        "migrate",
        "notch",
        "--to",
        "codeberg",
        "--to-owner",
        "meadow-forest",
        "--to-org",
        "--source",
        "github",
        "--dry-run",
    ]);
    assert_eq!(seen.one("repo"), Some("notch"));
    assert_eq!(seen.one("to"), Some("codeberg"));
    assert_eq!(seen.one("to-owner"), Some("meadow-forest"));
    assert!(seen.on("to-org"));
    assert_eq!(seen.one("source"), Some("github"));
    assert!(seen.on("dry-run"));
}

#[test]
fn archive_takes_its_overrides() {
    let seen = ran(&["archive", "notch", "--from", "github", "--owner", "woodland"]);
    assert_eq!(seen.ran, "archive");
    assert_eq!(seen.one("repo"), Some("notch"));
    assert_eq!(seen.one("from"), Some("github"));
    assert_eq!(seen.one("owner"), Some("woodland"));
}

#[test]
fn an_unknown_word_is_handed_to_the_tool_dispatch_which_refuses_it_by_name() {
    // The reader does not refuse it: a promoted tool of the content repository may be what it names.
    // The refusal, with the wording, is the dispatch's and is held in `tests/tools_dispatch.rs`.
    let seen = ran(&["nope"]);
    assert_eq!(seen.ran, "");
    assert_eq!(seen.all("tool"), ["nope"]);
}

#[test]
fn an_unknown_word_reaches_the_dispatch_with_its_flags_untouched() {
    let seen = ran(&["msg", "kiosk", "board", "--states", "--json"]);
    assert_eq!(seen.all("tool"), [
        "msg", "kiosk", "board", "--states", "--json"
    ]);
}

fn aimed(args: &[&str]) -> Seen {
    let mut all = vec!["release"];
    all.extend_from_slice(args);
    ran(&all)
}

#[test]
fn a_release_takes_a_level_or_a_version_at_most_one_and_neither_is_none() {
    let target = |args: &[&str]| aimed(args).target.expect("the verb takes a target");
    assert_eq!(
        target(&["run", "renki", "--version", "0.0.5-rc.2", "--dry-run"]).target(),
        Some(homma_api::Target::Version("0.0.5-rc.2".parse().unwrap()))
    );
    assert_eq!(
        target(&["plan", "renki", "--level", "patch"]).target(),
        Some(homma_api::Target::Level(homma_api::Level::Patch))
    );
    let both = target(&["run", "renki", "--level", "patch", "--version", "0.1.0"]);
    assert_eq!(
        both.fits().unwrap_err().to_string(),
        "homma: `--level` and `--version` cannot both be given"
    );
    // neither is a run of the members on lines of their own alone
    assert_eq!(target(&["plan", "renki"]).target(), None);
    assert!(target(&["plan", "renki"]).fits().is_ok());
    let line = refusal(&["release", "plan", "renki", "--version", "next"]);
    assert!(line.contains("`next`"), "{line}");
}

#[test]
fn a_release_run_takes_no_attach_and_a_plan_does_not() {
    // fails where the flag is not read into the run, or a plan takes it
    let no_attach = |args: &[&str]| aimed(args).on("no-attach");
    assert!(no_attach(&[
        "run",
        "renki",
        "--level",
        "patch",
        "--no-attach"
    ]));
    assert!(!no_attach(&["run", "renki", "--level", "patch"]));
    let line = refusal(&["release", "plan", "renki", "--no-attach"]);
    assert!(line.starts_with("homma: no flag `--no-attach`"), "{line}");
}

// Mutation: `oneshot` on the screen is offered as a command to type, which none of the engine's
// children is.
#[test]
fn oneshot_takes_a_model_and_a_prompts_file_and_is_on_no_screen() {
    let line = ["oneshot", "--model", "full-id", "--system-prompt-file", "/tmp/p"];
    let seen = ran(&line);
    assert_eq!(seen.ran, "oneshot");
    assert_eq!(seen.one("model"), Some("full-id"));
    assert_eq!(seen.one("system-prompt-file"), Some("/tmp/p"));
    let listed = |name: &str| commands().iter().any(|c| c.name == name && c.listed.get());
    assert!(listed("summarise") && !listed("oneshot"));
}

/// The design's own text, the template the document is generated from.
const THE_DESIGN: &str = include_str!("../../../../DESIGN.md.tmpl");

/// The groups the design's paragraph on a built-in command and a tool of the same name names, read
/// out of that paragraph in the order it gives them: the words between "every built-in command that
/// takes verbs," and ", and none is singled out", each in backticks, the last after "and".
fn the_designs_groups() -> Vec<String> {
    let text = THE_DESIGN.split_whitespace().collect::<Vec<_>>().join(" ");
    let (_, after) = text
        .split_once("A group is every built-in command that takes verbs, ")
        .expect("the design's paragraph on the groups");
    let (list, _) = after
        .split_once(", and none is singled out")
        .expect("the end of the paragraph's list");
    list.replace(" and ", ", ")
        .split(", ")
        .map(|name| name.trim_matches('`').to_owned())
        .collect()
}

#[test]
fn the_groups_are_the_commands_that_take_verbs_and_tools_is_not_one() {
    // A command that gains verbs is a group the moment it does, and the design's paragraph on the
    // built-ins names each one: this fails where the paragraph and the command line disagree.
    assert_eq!(groups().collect::<Vec<_>>(), the_designs_groups());
    let tools = commands()
        .iter()
        .find(|c| c.name == "tools")
        .expect("`tools` is a command");
    assert!(tools.sub.iter().count() > 0);
}

#[test]
fn every_group_hands_an_unknown_verb_on_with_its_flags_and_the_roots_flags_given() {
    for g in groups() {
        let seen = ran(&["--dir", "/ws", "-vv", g, "zzz-a-tool-verb", "--flag", "x"]);
        assert_eq!(seen.ran, g);
        assert_eq!(seen.all("verb"), ["zzz-a-tool-verb", "--flag", "x"], "{g}");
        assert_eq!(seen.globals.config, None, "{g}");
        assert_eq!(seen.globals.dir.as_deref(), Some(Path::new("/ws")), "{g}");
        assert_eq!(seen.globals.verbosity, 2, "{g}");
    }
}

#[test]
fn a_groups_own_verb_and_a_leaf_command_stay_the_built_ins() {
    for (argv, runs) in [
        (&["rules", "about", "x"][..], "rules about"),
        (&["rules", "render"], "rules render"),
        (&["agents", "render"], "agents render"),
        (&["repo", "config", "check"], "repo config check"),
        (&["status"], "status"),
        (&["tools", "check"], "tools check"),
    ] {
        assert_eq!(ran(argv).ran, runs, "{argv:?}");
    }
}

#[test]
fn a_group_with_no_word_at_all_runs_the_group_with_nothing_handed() {
    for g in groups() {
        let seen = ran(&[g]);
        assert_eq!(seen.ran, g);
        assert!(seen.all("verb").is_empty(), "{g}");
    }
}
