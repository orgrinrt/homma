//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The verbs of the engine that run outside every workspace, over the built launcher.
//!
//! The engine is a script that prints the directory it is run in, the workspace it is given and
//! its words, so a run that reached it says with which workspace and from where.

#[path = "support/placed.rs"]
mod placed;

use std::path::PathBuf;
use std::process::{Command, Output};

use homma::settings::OUTSIDE_WORKSPACE;
use placed::{Placed, said};

const ENGINE: &str = "#!/bin/sh\necho \"in $(pwd -P)\"\nfor word; do echo \"word $word\"; done\n";
/// The verbs let through.
const LET_THROUGH: [&str; 4] = ["search", "read", "more", "diff"];

/// A workspace with its engine, and a directory beside it that is in none.
struct Outside(Placed);

impl Outside {
    fn new() -> Outside {
        let placed = Placed::new(ENGINE, "");
        std::fs::create_dir(placed.path("elsewhere")).unwrap();
        Outside(placed)
    }

    fn elsewhere(&self) -> PathBuf {
        self.0.path("elsewhere")
    }

    /// The person's settings, naming `workspace` for a call outside one.
    fn names(&self, workspace: &str) {
        std::fs::write(
            self.0.path("cfg/homma.toml"),
            format!("{OUTSIDE_WORKSPACE} = \"{workspace}\"\n"),
        )
        .unwrap();
    }

    fn names_the_workspace(&self) {
        self.names(self.0.path("repo").to_str().unwrap());
    }

    /// The launcher with `args`, run in the directory outside.
    fn call(&self, args: &[&str]) -> Command {
        let mut call = self.0.launcher(args);
        call.current_dir(self.elsewhere());
        call
    }

    fn run(&self, args: &[&str]) -> Output {
        self.call(args).output().unwrap()
    }

    /// `out` is of an engine run in `at` for the workspace, with `words` after what the launcher
    /// gives it.
    #[track_caller]
    fn assert_reached(&self, out: &Output, at: &str, words: &[&str]) {
        assert!(out.status.success(), "{}", said(out));
        let mut wanted = vec![
            format!("in {}", self.0.path(at).display()),
            "word --dir".to_owned(),
            format!("word {}", self.0.path("repo").display()),
        ];
        wanted.extend(words.iter().map(|word| format!("word {word}")));
        let text = String::from_utf8_lossy(&out.stdout);
        assert_eq!(text.lines().collect::<Vec<_>>(), wanted, "{}", said(out));
    }
}

#[track_caller]
fn assert_refused(out: &Output, words: &[&str]) {
    assert!(!out.status.success(), "{}", said(out));
    assert!(out.stdout.is_empty(), "the engine ran: {}", said(out));
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(err.lines().count(), 1, "{}", said(out));
    for word in words {
        assert!(err.contains(word), "{word:?}: {}", said(out));
    }
}

// Mutation that fails it: a verb left out of the rows, the engine run in the workspace and not in
// the directory asked in, or the verb's words lost on the way.
#[test]
fn a_verb_about_the_directory_runs_there_with_the_engine_of_the_workspace_named() {
    let outside = Outside::new();
    outside.names_the_workspace();
    for verb in LET_THROUGH {
        let words = [verb, "a word", "--form", "prose"];
        outside.assert_reached(&outside.run(&words), "elsewhere", &words);
    }
}

// Mutation that fails it: every verb let through, with which a status outside is of a workspace
// that has nothing to do with the directory.
#[test]
fn a_verb_about_a_workspace_is_refused_outside_one_whatever_is_named() {
    let outside = Outside::new();
    outside.names_the_workspace();
    for args in [&["status"][..], &["release", "run"], &["save"], &["rules", "about", "x"], &[]] {
        assert_refused(&outside.run(args), &["no homma.toml found", "HOMMA_ROOT"]);
    }
}

// Mutation that fails it: a refusal that names no setting, a relative path read against the
// directory asked in, or a workspace with no manifest gone on with, which starts itself for ever.
#[test]
fn a_verb_let_through_is_refused_naming_the_setting_where_it_names_no_workspace() {
    let outside = Outside::new();
    let refused = |words: &[&str]| {
        assert_refused(&outside.run(&["search", "x"]), words);
    };
    refused(&["no homma.toml found", OUTSIDE_WORKSPACE, "homma config set"]);
    outside.names("../repo");
    refused(&[OUTSIDE_WORKSPACE, "relative"]);
    outside.names(outside.elsewhere().to_str().unwrap());
    refused(&[OUTSIDE_WORKSPACE, "no homma.toml in it"]);
}

// Mutation that fails it: the setting read before the workspace above or the variable, each of
// which is nearer to the call.
#[test]
fn a_workspace_above_and_the_variable_each_stand_before_the_setting() {
    let outside = Outside::new();
    outside.names("/nowhere/at/all");
    let out = outside.0.launcher(&["search", "x"]).output().unwrap();
    outside.assert_reached(&out, "repo", &["search", "x"]);
    let out = outside
        .call(&["search", "x"])
        .env("HOMMA_ROOT", outside.0.path("repo"))
        .output()
        .unwrap();
    outside.assert_reached(&out, "elsewhere", &["search", "x"]);
}

// Mutation that fails it: the exit or the words of a run that ended before the engine changed by
// its passing through the rows.
#[test]
fn a_verb_let_through_is_refused_in_a_workspace_as_any_other_is() {
    let outside = Outside::new();
    std::fs::write(outside.0.path("repo/homma.toml"), "content_repo = \"c\"\n").unwrap();
    std::fs::remove_file(outside.0.path("repo/homma.local.toml")).unwrap();
    let of = |verb: &str| outside.0.launcher(&[verb]).output().unwrap();
    let (through, other) = (of("search"), of("status"));
    assert_eq!(said(&through), said(&other));
    assert!(!through.status.success(), "{}", said(&through));
    assert!(said(&through).contains("pin found"), "{}", said(&through));
}

// Mutation that fails it: the variable passed over where it names no directory, with which the call
// runs with the workspace of the setting and says nothing of the one it asked for; or one that is
// set and empty refused, or one refused where a workspace is above.
#[test]
fn a_variable_that_names_no_directory_is_refused_outside_a_workspace() {
    let outside = Outside::new();
    outside.names_the_workspace();
    let with = |root: &str| {
        outside
            .call(&["search", "x"])
            .env("HOMMA_ROOT", root)
            .output()
            .unwrap()
    };
    assert_refused(&with("/nowhere/at/all"), &[
        "HOMMA_ROOT",
        "/nowhere/at/all",
        "not a directory",
    ]);
    outside.assert_reached(&with(""), "elsewhere", &["search", "x"]);
    let inside = outside
        .0
        .launcher(&["search", "x"])
        .env("HOMMA_ROOT", "/nowhere/at/all")
        .output()
        .unwrap();
    outside.assert_reached(&inside, "repo", &["search", "x"]);
}

// Mutation that fails it: the setting's path taken as written, with which a `~` is a relative one.
#[test]
fn a_workspace_named_from_the_home_directory_is_found_there() {
    let outside = Outside::new();
    outside.names("~/repo");
    let out = outside
        .call(&["search", "x"])
        .env("HOME", outside.0.path(""))
        .output()
        .unwrap();
    outside.assert_reached(&out, "elsewhere", &["search", "x"]);
}
