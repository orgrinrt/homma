//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The command line through the built binary: what a line reads as, how it is refused, the usage
//! screen and what is handed on.

use assert_cmd::Command;

#[cfg(unix)]
#[path = "command_line/on_a_terminal.rs"]
mod on_a_terminal;
#[cfg(unix)]
#[path = "support/pty.rs"]
mod pty;
#[path = "command_line/stated.rs"]
mod stated;
#[cfg(unix)]
#[path = "command_line/tools.rs"]
mod tools;

fn bin() -> Command {
    let mut c = Command::cargo_bin("homma-engine").expect("binary built");
    c.env_remove("RUST_LOG");
    c.env_remove("COLUMNS");
    c
}

/// What a line ended with: its status, its output and what it said on standard error.
struct Ran {
    code: i32,
    out:  String,
    err:  String,
}

fn line(args: &[&str]) -> Ran {
    let out = bin().args(args).output().expect("the binary runs");
    Ran {
        code: out.status.code().expect("a status"),
        out:  String::from_utf8(out.stdout).expect("text"),
        err:  String::from_utf8(out.stderr).expect("text"),
    }
}

/// A line under a workspace that is not there, so what gets past the reader stops at the manifest.
fn nowhere(args: &[&str]) -> Ran {
    let mut all = vec!["--dir", "/no/such/workspace"];
    all.extend_from_slice(args);
    line(&all)
}

/// `args` is read and run, and stops where the manifest is loaded.
fn reads(args: &[&str]) {
    let ran = nowhere(args);
    assert!(
        ran.err.contains("loading config from"),
        "{args:?} did not get as far as the manifest: {}",
        ran.err
    );
}

/// `args` is refused with exactly the line `expected`, and exit 2.
fn refused(args: &[&str], expected: &str) {
    let ran = line(args);
    assert_eq!(ran.err, format!("{expected}\n"), "{args:?}");
    assert_eq!(ran.code, 2, "{args:?}");
    assert_eq!(ran.out, "", "{args:?}");
}

/// `args` is refused with a line opening `opens`, and exit 2.
fn refused_opening(args: &[&str], opens: &str) {
    let ran = line(args);
    assert!(ran.err.starts_with(opens), "{args:?}: {}", ran.err);
    assert_eq!(ran.err.lines().count(), 1, "{args:?}: {}", ran.err);
    assert_eq!(ran.code, 2, "{args:?}");
}

#[test]
fn the_config_flag_is_read_in_both_spellings_glued_with_an_equals_sign_and_apart() {
    let path = "/no/such/manifest.toml";
    for flag in [
        vec!["--config".to_string(), path.to_string()],
        vec![format!("--config={path}")],
        vec!["-c".to_string(), path.to_string()],
        vec![format!("-c={path}")],
        vec![format!("-c{path}")],
    ] {
        let mut args: Vec<&str> = flag.iter().map(String::as_str).collect();
        args.push("verify");
        let ran = line(&args);
        assert!(
            ran.err.contains(&format!("loading config from {path}")),
            "{args:?}: {}",
            ran.err
        );
        assert_eq!(ran.code, 2, "{args:?}");
    }
}

#[test]
fn the_roots_flags_are_read_before_and_after_a_verb() {
    for args in [
        &["--dir", "/no/such/w", "verify"][..],
        &["--dir=/no/such/w", "verify"],
        &["verify", "--dir", "/no/such/w"],
        &["verify", "--dir=/no/such/w"],
    ] {
        let ran = line(args);
        assert!(
            ran.err
                .contains("loading config from /no/such/w/homma.toml"),
            "{args:?}: {}",
            ran.err
        );
    }
    for args in [&["--output", "json", "-vv", "--verbose", "tools"][..], &[
        "tools",
        "--output=json",
        "-v",
    ]] {
        let mut all = vec!["--dir", "/no/such/w"];
        all.extend_from_slice(args);
        let ran = line(&all);
        #[cfg(unix)]
        assert!(
            ran.out.trim_start().starts_with('{'),
            "{args:?}: {}",
            ran.out
        );
        #[cfg(not(unix))]
        assert!(ran.err.contains("unix only"), "{args:?}: {}", ran.err);
    }
}

#[test]
fn a_groups_flag_read_below_is_read_before_and_after_its_verb() {
    let ws = tempfile::tempdir().unwrap();
    std::fs::write(ws.path().join("homma.toml"), "[workspace]\nname = \"w\"\n").unwrap();
    let dir = ws.path().to_str().unwrap();
    let before = line(&["--dir", dir, "surface", "--format", "json", "guarded"]);
    let after = line(&["--dir", dir, "surface", "guarded", "--format=json"]);
    assert_eq!(before.code, 0, "{}", before.err);
    assert!(before.out.starts_with('['), "{}", before.out);
    assert_eq!(before.out, after.out);
    // THE CONTROL: without the flag the lines are text.
    assert!(
        !line(&["--dir", dir, "surface", "guarded"])
            .out
            .starts_with('[')
    );
}

#[test]
fn a_groups_flag_alone_is_refused_before_a_verb_and_unknown_after_one() {
    for (args, flag) in [
        (&["start", "--role", "x", "plan"][..], "role"),
        (&["release", "versions", "--all", "plan"], "all"),
        (
            &["release", "versions", "--manifest", "m", "plan"],
            "manifest",
        ),
        (
            &["release", "versions", "--manifest", "m", "retag"],
            "manifest",
        ),
        (
            &["release", "auth", "--no-browser", "fix", "jsr"],
            "no-browser",
        ),
        (&["release", "auth", "--no-browser", "env"], "no-browser"),
        (&["release", "estate", "--json", "x", "jumps"], "json"),
        (&["--version", "status"], "version"),
    ] {
        refused(
            args,
            &format!("homma: `--{flag}` is not read once a command is named"),
        );
    }
    refused_opening(&["start", "plan", "--role", "x"], "homma: no flag `--role`");
    refused_opening(
        &["release", "versions", "plan", "--all"],
        "homma: no flag `--all`",
    );
    refused_opening(
        &["release", "estate", "jumps", "--json", "x"],
        "homma: no flag `--json`",
    );
    refused_opening(
        &["release", "versions", "retag", "--manifest", "m"],
        "homma: no flag `--manifest`",
    );
    for verb in [
        &["status"][..],
        &["forget", "jsr"],
        &["expiry", "jsr", "none"],
        &["token", "jsr"],
        &["npmrc"],
        &["env"],
        &["diagnose", "jsr"],
    ] {
        let mut args = vec!["release", "auth"];
        args.extend_from_slice(verb);
        args.push("--no-browser");
        refused_opening(&args, "homma: no flag `--no-browser`");
    }
    // The same spelling, declared by the verb, is the verb's.
    reads(&["release", "auth", "--no-browser"]);
    reads(&["release", "auth", "fix", "jsr", "--no-browser"]);
    reads(&["release", "versions", "plan", "--manifest", "m"]);
    reads(&["release", "versions", "tag", "--manifest", "m"]);
    reads(&["release", "versions", "--manifest", "m"]);
    reads(&["start", "prompt", "--role", "x", "--text"]);
    reads(&["release", "run", "r", "--version", "1.0.0"]);
}

#[test]
fn each_refusal_is_one_line_and_exit_2() {
    refused(
        &["status", "--ful"],
        "homma: no flag `--ful`; did you mean `--full`?",
    );
    refused(
        &["tools", "lis"],
        "homma: no command `lis`; did you mean `list`?",
    );
    refused(&["status", "--dir"], "homma: `--dir` wants a value");
    refused(
        &["--config", "a", "status", "--config", "b"],
        "homma: `--config` was given twice",
    );
    refused(
        &["--dir", "a", "--dir=b", "--help"],
        "homma: `--dir` was given twice",
    );
    refused(&["capture"], "homma: `--title` is missing");
    refused(&["migrate", "--to", "x"], "homma: <repo> is missing");
    refused(&["status", "x"], "homma: `x` is one word too many");
    refused(&["status", "--full=yes"], "homma: `--full` takes no value");
    refused_opening(
        &["--output", "yaml", "status"],
        "homma: `yaml` is no <format> for `--output`: ",
    );
    refused_opening(
        &["what", "x", "--limit", "0"],
        "homma: `0` is no <count> for `--limit`: ",
    );
    refused_opening(
        &["release", "plan", "--level", "huge"],
        "homma: `huge` is no <level> for `--level`: ",
    );
}

#[test]
fn a_name_that_is_no_built_in_and_no_tool_keeps_the_tools_refusal() {
    let ran = nowhere(&["statsu"]);
    assert!(
        ran.err
            .starts_with("error: there is no command or tool named `statsu`;"),
        "{}",
        ran.err
    );
    #[cfg(unix)]
    assert!(ran.err.contains("`homma status`"), "{}", ran.err);
    assert_eq!(ran.code, 2);
}

#[test]
fn each_rule_between_flags_is_refused_with_its_line() {
    let whole = |a: &str, b: &str, c: &str| {
        format!("homma: `--{a}`, `--{b}` and `--{c}` are given together or not at all")
    };
    let both = |a: &str, b: &str| format!("homma: {a} and {b} cannot both be given");
    let only = |a: &str, b: &str| format!("homma: {a} is read only with {b}");
    for (args, expected) in [
        (
            &["release", "plan", "--level", "patch", "--version", "1.0.0"][..],
            both("`--level`", "`--version`"),
        ),
        (
            &["release", "gate", "--hook", "--sha", "x"],
            both("`--hook`", "`--sha`"),
        ),
        (
            &["release", "gate", "--hook", "--post", "x"],
            both("`--hook`", "`--post`"),
        ),
        (
            &["release", "gate", "--post", "a", "--sha", "b"],
            both("`--post`", "`--sha`"),
        ),
        (
            &["release", "gate", "--await"],
            only("`--await`", "`--post`"),
        ),
        (
            &["rules", "load", "--all", "--role", "x"],
            both("`--all`", "`--role`"),
        ),
        (
            &["rules", "load", "--all", "--place", "cloud"],
            both("`--all`", "`--place`"),
        ),
        (
            &["rules", "render", "--principles", "p"],
            whole("principles", "principle-prefix", "principle-title"),
        ),
        (
            &["tools", "uncovered", "--principle-title", "t"],
            whole("principles", "principle-prefix", "principle-title"),
        ),
        (
            &["skills", "render", "--mode-prefix", "m"],
            whole("modes", "mode-prefix", "mode-body-max"),
        ),
        (
            &["agents", "render", "someone"],
            only("`<seat>`", "`--against`"),
        ),
        (
            &["seat", "given", "--list", "l"],
            only("`--list`", "`--against`"),
        ),
        (
            &["what"],
            "homma: one of `<word>` and `--brief` must be given".to_string(),
        ),
        (
            &["what", "x", "--brief", "f"],
            both("`<word>`", "`--brief`"),
        ),
        (
            &["release", "versions", "--all", "acre"],
            both("`--all`", "`<repo>`"),
        ),
    ] {
        refused(args, &expected);
    }
    // THE CONTROL: each of a pair alone is read.
    reads(&["release", "versions", "--all"]);
    reads(&["release", "versions", "acre"]);
    // THE CONTROL: a set given whole is read.
    reads(&[
        "rules",
        "render",
        "--principles",
        "p",
        "--principle-prefix",
        "a",
        "--principle-title",
        "b",
    ]);
}

#[test]
fn a_list_over_its_bound_is_refused_naming_it() {
    let many = |head: &[&'static str], word: &[&'static str], times: usize| {
        let mut args = head.to_vec();
        for _ in 0 .. times {
            args.extend_from_slice(word);
        }
        args
    };
    refused(
        &many(&["seat", "check"], &["a"], 33),
        "homma: <name> holds at most 32",
    );
    refused(
        &many(&["what", "x"], &["--kind", "tool"], 17),
        "homma: `--kind` holds at most 16",
    );
    refused(
        &many(&["ask"], &["w"], 65),
        "homma: <question> holds at most 64",
    );
    refused(
        &many(&["what"], &["w"], 65),
        "homma: <word> holds at most 64",
    );
    // THE CONTROL: at the bound the line is read.
    reads(&many(&["seat", "check"], &["a"], 32));
    reads(&many(&["ask"], &["w"], 64));
}

#[cfg(unix)]
#[test]
fn an_argument_that_is_not_text_is_refused_with_its_position() {
    use std::os::unix::ffi::OsStrExt;
    let out = bin()
        .arg("status")
        .arg(std::ffi::OsStr::from_bytes(b"a\xffb"))
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        "homma: argument 2 is not text\n"
    );
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn help_is_printed_at_every_depth_with_exit_0_and_without_the_unlisted_commands() {
    for (args, opens) in [
        (&["--help"][..], "usage: homma <command>"),
        (&["-h"], "usage: homma <command>"),
        (&["release", "--help"], "usage: homma release <command>"),
        (
            &["release", "versions", "plan", "-h"],
            "usage: homma release versions plan",
        ),
        (&["help", "release"], "usage: homma release <command>"),
    ] {
        let ran = nowhere(args);
        assert_eq!(ran.code, 0, "{args:?}: {}", ran.err);
        assert!(ran.out.starts_with(opens), "{args:?}: {}", ran.out);
        assert_eq!(ran.err, "", "{args:?}");
    }
    let text = nowhere(&["start", "--help"]).out;
    let row = |name: &str| text.lines().any(|l| l.starts_with(&format!("  {name} ")));
    assert!(row("plan") && row("wait") && row("prompt"), "{text}");
    assert!(!row("run") && !row("removal") && !row("found"), "{text}");
}

#[test]
fn a_bare_group_prints_its_screen_and_ends_with_2() {
    for (args, opens) in [
        (&["rules"][..], "usage: homma rules <command>"),
        (&["release"], "usage: homma release <command>"),
        (
            &["surface", "--format", "json"],
            "usage: homma surface <command>",
        ),
        (&["repo", "config"], "usage: homma repo config <command>"),
        (
            &["identity", "lease"],
            "usage: homma identity lease <command>",
        ),
        (&[], "usage: homma <command>"),
    ] {
        let ran = nowhere(args);
        assert_eq!(ran.code, 2, "{args:?}: {}", ran.err);
        assert_eq!(ran.out, "", "{args:?}");
        assert!(ran.err.starts_with(opens), "{args:?}: {}", ran.err);
    }
}

#[test]
fn the_version_alone_prints_it() {
    for flag in ["--version", "-V"] {
        let ran = line(&[flag]);
        assert_eq!(ran.code, 0, "{}", ran.err);
        assert!(ran.out.starts_with("homma "), "{}", ran.out);
        assert_eq!(ran.out.lines().count(), 1, "{}", ran.out);
    }
}

/// Whether the manifest table `table` names `clap`, by its key or the package it renames.
fn names_clap(table: Option<&toml::Value>) -> bool {
    table.and_then(toml::Value::as_table).is_some_and(|deps| {
        deps.iter().any(|(name, row)| {
            name == "clap" || row.get("package").and_then(toml::Value::as_str) == Some("clap")
        })
    })
}

#[test]
fn no_crate_of_the_workspace_depends_on_clap() {
    let mut manifests = vec![
        std::path::PathBuf::from("../../Cargo.toml"),
        std::path::PathBuf::from("../../../Cargo.toml"),
        std::path::PathBuf::from("../../../launcher/Cargo.toml"),
    ];
    for member in std::fs::read_dir("..").unwrap() {
        let manifest = member.unwrap().path().join("Cargo.toml");
        if manifest.is_file() {
            manifests.push(manifest);
        }
    }
    assert!(manifests.len() > 4, "{manifests:?}");
    for path in manifests {
        let manifest: toml::Value =
            toml::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let mut tables = vec![&manifest];
        tables.extend(manifest.get("workspace"));
        if let Some(targets) = manifest.get("target").and_then(toml::Value::as_table) {
            tables.extend(targets.values());
        }
        for table in tables {
            for kind in ["dependencies", "dev-dependencies", "build-dependencies"] {
                assert!(
                    !names_clap(table.get(kind)),
                    "{} depends on clap",
                    path.display()
                );
            }
        }
    }
}
