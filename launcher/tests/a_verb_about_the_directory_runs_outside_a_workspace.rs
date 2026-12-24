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

use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Output};

use homma::settings::OUTSIDE_WORKSPACE;
use homma::{outside, workspace};
use placed::{Placed, said};

const ENGINE: &str = "#!/bin/sh\necho \"in $(pwd -P)\"\nfor word; do echo \"word $word\"; done\n";
/// The verbs let through.
const LET_THROUGH: [&str; 4] = ["search", "read", "more", "diff"];

/// A workspace with its engine, and a directory beside it that is in none.
struct Outside(Placed);

impl Outside {
    fn new() -> Outside {
        Outside::of(ENGINE)
    }

    /// The same with the script `engine` as its engine.
    fn of(engine: &str) -> Outside {
        let placed = Placed::new(engine, "");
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
// that has nothing to do with the directory. The last is a verb let through behind a flag of the
// engine's, which no row is told by.
#[test]
fn a_verb_about_a_workspace_is_refused_outside_one_whatever_is_named() {
    let outside = Outside::new();
    outside.names_the_workspace();
    for args in [
        &["status"][..],
        &["release", "run"],
        &["save"],
        &["rules", "about", "x"],
        &["replace", "x", "y"],
        &[],
        &["--output", "json", "search", "x"],
    ] {
        assert_refused(&outside.run(args), &["no homma.toml found", "HOMMA_ROOT"]);
    }
}

// Mutation that fails it: a refusal that names no setting, a relative path read against the
// directory asked in, or a workspace with no manifest gone on with, which is then refused for a pin
// nobody wrote and not for the setting.
#[test]
fn a_verb_let_through_is_refused_naming_the_setting_where_it_names_no_workspace() {
    let outside = Outside::new();
    let refused = |words: &[&str]| {
        assert_refused(&outside.run(&["search", "x"]), words);
    };
    refused(&["no homma.toml found", OUTSIDE_WORKSPACE, "homma config set"]);
    outside.names("../repo");
    refused(&[OUTSIDE_WORKSPACE, "../repo", "absolute"]);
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
    let out = outside
        .call(&["search", "x"])
        .env("HOME", "home")
        .output()
        .unwrap();
    assert_refused(&out, &[OUTSIDE_WORKSPACE, "home/repo", "HOME"]);
}

// Mutation that fails it: a row more, for `replace` say, or a second command of the launcher's own
// left out of the rows of the process entry.
#[test]
fn the_rows_are_the_launchers_own_commands_and_the_verbs_let_through() {
    let own = workspace::COMMANDS.iter().map(|row| row.name);
    let wanted: Vec<_> = own.chain(LET_THROUGH).collect();
    let rows: Vec<_> = outside::COMMANDS.iter().map(|row| row.name).collect();
    assert_eq!(rows, wanted);
}

// Mutation that fails it: the second run waited on and its exit made the launcher's own.
#[test]
fn the_exit_of_a_verb_let_through_is_the_engines() {
    let outside = Outside::of("#!/bin/sh\nexit 7\n");
    outside.names_the_workspace();
    let out = outside.run(&["search", "x"]);
    assert_eq!(out.status.code(), Some(7), "{}", said(&out));
}

// Mutation that fails it: the second run started with the words after the verb alone, with which
// what the launcher was told before it is lost.
#[test]
fn a_flag_of_the_launchers_holds_before_the_verb_and_after_it() {
    let outside = Outside::new();
    let named = format!("{OUTSIDE_WORKSPACE}={}", outside.0.path("repo").display());
    for args in [["--cfg", &named, "search", "x"], ["search", "x", "--cfg", &named]] {
        outside.assert_reached(&outside.run(&args), "elsewhere", &["search", "x"]);
    }
    outside.names_the_workspace();
    // An engine that is given needs no pin of the workspace.
    std::fs::write(outside.0.path("repo/homma.toml"), "").unwrap();
    let missing = outside.0.path("no-engine");
    let out = outside.run(&["--engine", missing.to_str().unwrap(), "search", "x"]);
    assert_refused(&out, &[missing.to_str().unwrap()]);
}

// Mutation that fails it: the second run started under the name of the file, with which `renki` leaves
// the word `homma` that cargo gives a command of its own before the verb.
#[test]
fn a_launcher_started_as_a_command_of_cargo_reaches_the_engine_with_the_same_words() {
    let outside = Outside::new();
    outside.names_the_workspace();
    let out = outside
        .call(&["homma", "search", "x"])
        .arg0("cargo-homma")
        .output()
        .unwrap();
    outside.assert_reached(&out, "elsewhere", &["search", "x"]);
}

// Mutation that fails it: a manifest that is refused by the second run alone, whose line gives the
// name `homma.toml`, which the person's own file has too, and says nothing of the setting.
#[test]
fn a_named_workspace_whose_manifest_is_refused_is_refused_naming_the_file_and_the_setting() {
    let outside = Outside::new();
    outside.names_the_workspace();
    let root = outside.0.path("repo");
    let pinned = std::fs::read_to_string(root.join("homma.toml")).unwrap();
    let built = std::fs::read_to_string(root.join("homma.local.toml")).unwrap();
    for (manifest, layer, words) in [
        ("homma_rev =\n".to_owned(), "", &["homma.toml:1"][..]),
        (pinned.clone(), "homma_rev =\n", &["homma.local.toml:1"]),
        (pinned.clone() + "[meta]\nnothing = 1\n", "", &[
            "homma.toml",
            "nothing",
        ]),
        (format!("{OUTSIDE_WORKSPACE} = \"/x\"\n{pinned}"), "", &[
            "homma.toml",
            "user setting",
        ]),
        ("content_repo = \"c\"\n".to_owned(), "", &[
            "homma.toml",
            "homma_version",
        ]),
    ] {
        std::fs::write(root.join("homma.toml"), &manifest).unwrap();
        std::fs::write(root.join("homma.local.toml"), layer).unwrap();
        let out = outside.run(&["search", "x"]);
        assert_refused(&out, &[OUTSIDE_WORKSPACE, root.to_str().unwrap()]);
        assert_refused(&out, words);
    }
    std::fs::write(root.join("homma.toml"), pinned).unwrap();
    std::fs::write(root.join("homma.local.toml"), built).unwrap();
    outside.assert_reached(&outside.run(&["search", "x"]), "elsewhere", &[
        "search", "x",
    ]);
}

// Mutation that fails it: a path that is relative kept, and refused at the next search alone; or one
// of the three that are taken refused.
#[test]
fn a_relative_path_is_refused_as_it_is_set_and_leaves_the_file_as_it_was() {
    let outside = Outside::new();
    let kept = || std::fs::read_to_string(outside.0.path("cfg/homma.toml")).unwrap();
    for path in ["/a/workspace", "~", "~/workspace", ""] {
        let out = outside.run(&["config", "set", OUTSIDE_WORKSPACE, path]);
        assert!(out.status.success(), "{path:?}: {}", said(&out));
        assert_eq!(kept(), format!("{OUTSIDE_WORKSPACE} = \"{path}\"\n"));
    }
    outside.names("/a/workspace");
    let before = kept();
    for path in ["../repo", "repo", ".", "~repo", " /a/workspace"] {
        let out = outside.run(&["config", "set", OUTSIDE_WORKSPACE, path]);
        assert_refused(&out, &[OUTSIDE_WORKSPACE, path, "absolute"]);
        assert_eq!(kept(), before, "{path:?}");
    }
}

// Mutation that fails it: a verb let through that the setting's own line leaves out, or the line
// saying no more of that workspace than that its engine runs.
#[test]
fn the_settings_own_line_names_each_verb_and_all_of_the_workspace_that_serves_it() {
    let outside = Outside::new();
    let out = outside.run(&["config", "schema"]);
    let schema = String::from_utf8_lossy(&out.stdout);
    let line = schema
        .lines()
        .find(|line| line.starts_with(&format!("{OUTSIDE_WORKSPACE}\t")))
        .unwrap_or_else(|| panic!("{}", said(&out)));
    for verb in LET_THROUGH {
        assert!(line.contains(&format!("{verb}`")), "{verb}: {line}");
    }
    for word in ["engine", "settings", "store", "model", "empty refuses"] {
        assert!(line.contains(word), "{word}: {line}");
    }
}

// Mutation that fails it: the variable that names no directory passed over, or the second run started
// without it, with each of which the launcher starts itself again for as long as the setting holds.
//
// A program run from a file that was removed since is told by linux that its file is `<path> (deleted)`.
// The script that is put there is so what the launcher starts in its own place: it counts the
// start, spoils the variable where there is one, goes on as the launcher and gives up at the third.
#[cfg(target_os = "linux")]
#[test]
fn a_run_the_launcher_started_that_finds_no_root_starts_no_other() {
    use std::os::fd::AsRawFd;

    let outside = Outside::new();
    outside.names_the_workspace();
    let (copy, starts) = (outside.0.path("launcher"), outside.0.path("starts"));
    // Copied by a child, so that this process never holds open for writing a file that runs.
    let copied = Command::new("cp")
        .args([env!("CARGO_BIN_EXE_homma").as_ref(), copy.as_os_str()])
        .status()
        .unwrap();
    assert!(copied.success());
    let open = std::fs::File::open(&copy).unwrap();
    std::fs::remove_file(&copy).unwrap();
    let removed = format!("/proc/{}/fd/{}", std::process::id(), open.as_raw_fd());
    let own = outside.0.path("launcher (deleted)");
    homma_fixture::script(
        &own,
        &format!(
            "#!/bin/sh\necho start >> '{starts}'\n[ \"$(wc -l < '{starts}')\" -lt 3 ] || exit 9\n\
             [ -z \"$HOMMA_ROOT\" ] || export HOMMA_ROOT=\"$HOMMA_ROOT/gone\"\nexec {removed} \"$@\"\n",
            starts = starts.display()
        ),
        0o755,
    );
    let of = outside.call(&["search", "x"]);
    let mut first = Command::new(&removed);
    first
        .args(of.get_args())
        .current_dir(outside.elsewhere())
        .env_clear();
    first.envs(
        of.get_envs()
            .filter_map(|(name, value)| Some((name, value?))),
    );
    let out = first.output().unwrap();
    assert_refused(&out, &["HOMMA_ROOT", "repo/gone", "not a directory"]);
    assert_eq!(
        std::fs::read_to_string(&starts).unwrap(),
        "start\n",
        "{}",
        said(&out)
    );
}
