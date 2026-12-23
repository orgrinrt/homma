//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A call taken up by the next, by the built engine over a planted repository: `homma sample`
//! answers through the frame, and `homma more <n>` takes up what it kept.

mod support;

use std::path::{Path, PathBuf};

use support::{bin, clone_at, git_in, minimal_config_toml};

/// The lines `homma sample --lines <lines>` prints, whole.
fn sample_text(lines: usize) -> String {
    (1 ..= lines)
        .map(|i| format!("line {i} of {lines}\n"))
        .collect()
}

/// A manifest that cuts an answer at `cap` bytes, written at `root`.
fn manifest(root: &Path, cap: usize) {
    let text = format!("{}\n[more]\ncap_bytes = {cap}\n", minimal_config_toml());
    std::fs::write(root.join("homma.toml"), text).unwrap();
}

/// A repository holding a manifest that cuts at `cap` bytes: the directory to keep, and its root.
fn workspace(cap: usize) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    clone_at(dir.path(), "ws", None);
    let root = dir.path().join("ws");
    manifest(&root, cap);
    (dir, root)
}

/// What a run of the engine in `root` gave, handed the directory as the launcher hands it: its exit,
/// and what it printed on each stream.
fn run(root: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = bin()
        .current_dir(root)
        .arg("--dir")
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// The number the line of a cut names, and the bytes it says were printed and were there.
fn cut(err: &str) -> (String, usize, usize) {
    let said = err.trim_end();
    assert_eq!(said.lines().count(), 1, "one line says the cut: {err}");
    let (counts, number) = said
        .strip_prefix("homma: ")
        .and_then(|rest| rest.split_once(" bytes; the rest: homma more "))
        .unwrap_or_else(|| panic!("not the line of a cut: {err}"));
    let (printed, whole) = counts.split_once(" of ").unwrap();
    (
        number.to_string(),
        printed.parse().unwrap(),
        whole.parse().unwrap(),
    )
}

/// The entries of the store of the repository at `root`.
fn kept(root: &Path) -> Vec<String> {
    let Ok(read) = std::fs::read_dir(root.join(".git/homma/more")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = read
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| name.bytes().all(|b| b.is_ascii_digit()))
        .collect();
    names.sort();
    names
}

// Mutation that fails it: a rest printed whole by `more`, a line printed twice or left out at a cut,
// a cut inside a line, or the line of the cut on standard output.
#[test]
fn a_long_answer_is_read_a_cap_at_a_time_and_every_line_comes_once() {
    let (_dir, root) = workspace(200);
    let whole = sample_text(100);
    let (code, out, err) = run(&root, &["sample", "--lines", "100"]);
    assert_eq!(code, Some(0), "{err}");
    let (mut number, printed, of) = cut(&err);
    assert_eq!((printed, of), (out.len(), whole.len()));
    assert!(out.len() <= 200 && out.ends_with('\n'), "{out:?}");
    let mut read = out;
    let mut parts = 1;
    loop {
        let (code, out, err) = run(&root, &["more", &number]);
        assert_eq!(code, Some(0), "{err}");
        read.push_str(&out);
        parts += 1;
        if err.is_empty() {
            assert!(out.len() <= 400, "the last part is of up to two caps");
            break;
        }
        assert!(out.len() <= 200 && out.ends_with('\n'), "{out:?}");
        number = cut(&err).0;
    }
    assert_eq!(read, whole);
    assert!(parts >= 4, "{parts} parts");
}

// Mutation that fails it: a cut wherever the text passes the cap, which pays a second call for a
// rest shorter than the cap.
#[test]
fn an_answer_of_two_caps_is_whole_and_one_of_a_line_more_is_cut() {
    let whole = sample_text(8);
    assert_eq!(whole.len() % 2, 0, "the fixture's text halves");
    let (_dir, root) = workspace(whole.len() / 2);
    let (code, out, err) = run(&root, &["sample", "--lines", "8"]);
    assert_eq!(
        (code, out.as_str(), err.as_str()),
        (Some(0), whole.as_str(), "")
    );
    assert_eq!(kept(&root), Vec::<String>::new());
    let (code, out, err) = run(&root, &["sample", "--lines", "9"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(out.len() <= whole.len() / 2, "{out:?}");
    cut(&err);
    assert_eq!(kept(&root).len(), 1);
}

// Mutation that fails it: `--all` or the JSON form cut as any rest is, or a rest printed whole kept
// again.
#[test]
fn a_rest_is_printed_whole_by_all_and_under_json_and_nothing_more_is_kept() {
    let (_dir, root) = workspace(200);
    let whole = sample_text(100);
    let (_, out, err) = run(&root, &["sample", "--lines", "100"]);
    let (number, ..) = cut(&err);
    let rest = &whole[out.len() ..];
    let before = kept(&root);
    for form in [&["more", &number, "--all"][..], &["--output", "json", "more", &number]] {
        let (code, out, err) = run(&root, form);
        assert_eq!(
            (code, out.as_str(), err.as_str()),
            (Some(0), rest, ""),
            "{form:?}"
        );
    }
    assert_eq!(kept(&root), before);
    // and a verb's own answer under JSON is whole and keeps nothing
    let (_dir, fresh) = workspace(200);
    let (code, out, err) = run(&fresh, &["--output", "json", "sample", "--lines", "100"]);
    assert_eq!(
        (code, out.as_str(), err.as_str()),
        (Some(0), whole.as_str(), "")
    );
    assert_eq!(kept(&fresh), Vec::<String>::new());
}

/// What `bash`, not interactive and reading no start file, gave for `line` run in `root` with the
/// engine first on its path as `homma`.
#[cfg(unix)]
fn typed(root: &Path, line: &str) -> (Option<i32>, String, String) {
    let bin_dir = root.parent().unwrap().join("bin");
    std::fs::create_dir_all(&bin_dir).unwrap();
    let homma = bin_dir.join("homma");
    if !homma.exists() {
        std::os::unix::fs::symlink(assert_cmd::cargo::cargo_bin("homma-engine"), &homma).unwrap();
    }
    let path = std::env::join_paths(
        std::iter::once(bin_dir).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let out = std::process::Command::new("bash")
        .args(["--noprofile", "--norc", "-c", line])
        .current_dir(root)
        .env("PATH", path)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

// Mutation that fails it: a choice printed as a number, or as words a shell does not read back as
// the line; a choice's line not beginning with the one name on the path.
#[cfg(unix)]
#[test]
fn a_choice_is_a_line_of_homma_that_a_shell_runs_as_printed() {
    let (_dir, root) = workspace(200);
    let (code, out, err) = run(&root, &["sample", "--lines", "3", "--choices", "2"]);
    assert_eq!((code, err.as_str()), (Some(0), ""));
    let choices = out.strip_prefix(sample_text(3).as_str()).unwrap();
    assert_eq!(
        choices,
        "10 lines: homma sample --lines=10\n20 lines: homma sample --lines=20\n"
    );
    assert_eq!(kept(&root), Vec::<String>::new(), "a choice is not kept");
    for (line, lines) in [("homma sample --lines=10", 10), ("homma sample --lines=20", 20)] {
        let (code, out, err) = typed(&root, line);
        assert_eq!(
            (code, out.as_str()),
            (Some(0), sample_text(lines).as_str()),
            "{err}"
        );
    }
}

// Mutation that fails it: the choices left off an answer that is cut, or printed before its head,
// or kept with its rest.
#[test]
fn a_cut_answer_prints_its_choices_after_its_head_and_keeps_its_rest_alone() {
    let (_dir, root) = workspace(200);
    let whole = sample_text(100);
    let (code, out, err) = run(&root, &["sample", "--lines", "100", "--choices", "1"]);
    assert_eq!(code, Some(0), "{err}");
    let (number, printed, _) = cut(&err);
    let choice = "10 lines: homma sample --lines=10\n";
    let head = out
        .strip_suffix(choice)
        .unwrap_or_else(|| panic!("{out:?}"));
    assert_eq!(
        head.len(),
        printed,
        "the line of the cut counts the text alone"
    );
    let (code, rest, err) = run(&root, &["more", &number, "--all"]);
    assert_eq!((code, err.as_str()), (Some(0), ""));
    assert_eq!(format!("{head}{rest}"), whole);
}

// Mutation that fails it: a verb found only by a function or an alias of a shell's start file,
// which this shell reads none of; or a store found from the directory the first call ran in alone.
#[cfg(unix)]
#[test]
fn a_call_is_taken_up_from_a_shell_that_is_not_interactive_and_from_a_linked_worktree() {
    let (dir, root) = workspace(200);
    let whole = sample_text(40);
    let (code, out, err) = typed(&root, "homma sample --lines 40");
    assert_eq!(code, Some(0), "{err}");
    let (number, ..) = cut(&err);
    let (code, rest, err) = typed(&root, &format!("homma more {number} --all"));
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(format!("{out}{rest}"), whole);
    // a worktree of the same clone shares the store
    for args in [
        &["config", "user.email", "t@t"][..],
        &["config", "user.name", "t"],
        &["config", "commit.gpgsign", "false"],
        &["commit", "-q", "--allow-empty", "-m", "first"],
        &["worktree", "add", "-q", "../linked"],
    ] {
        git_in(&root, args);
    }
    let linked = dir.path().join("linked");
    manifest(&linked, 200);
    let (code, again, err) = run(&linked, &["more", &number, "--all"]);
    assert_eq!((code, again.as_str()), (Some(0), rest.as_str()), "{err}");
}

// Mutation that fails it: a number with nothing under it answered with nothing and exit 0, or the
// number of an entry that is gone run on to another's.
#[test]
fn a_number_that_names_nothing_kept_is_one_line_and_exit_1() {
    let (_dir, root) = workspace(200);
    let (code, out, err) = run(&root, &["more", "5"]);
    assert_eq!(
        (code, out.as_str(), err.as_str()),
        (Some(1), "", "homma: nothing is kept under 5\n")
    );
    let (_, _, err) = run(&root, &["sample", "--lines", "100"]);
    let (first, ..) = cut(&err);
    let (_, _, err) = run(&root, &["sample", "--lines", "100"]);
    let (second, ..) = cut(&err);
    assert_ne!(first, second, "two answers kept get two numbers");
    std::fs::remove_file(root.join(".git/homma/more").join(&first)).unwrap();
    let (code, out, err) = run(&root, &["more", &first]);
    assert_eq!(
        (code, out.as_str(), err),
        (
            Some(1),
            "",
            format!("homma: nothing is kept under {first}\n")
        )
    );
    // the reader refuses what is no number, and a bare `more`
    assert_eq!(run(&root, &["more", "two"]).0, Some(2));
    assert_eq!(run(&root, &["more"]).0, Some(2));
}

// Mutation that fails it: a cut made where the rest cannot be kept, which loses it, or the verb
// failed for want of a repository.
#[test]
fn outside_a_repository_nothing_is_cut_and_one_line_says_why() {
    let dir = tempfile::tempdir().unwrap();
    manifest(dir.path(), 200);
    let (code, out, err) = run(dir.path(), &["sample", "--lines", "100"]);
    assert_eq!(
        (code, out.as_str()),
        (Some(0), sample_text(100).as_str()),
        "{err}"
    );
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(
        err.starts_with("homma: nothing is cut, since nothing can be kept: "),
        "{err}"
    );
    // and with no manifest at all the verb answers by the defaults
    let bare = tempfile::tempdir().unwrap();
    let (code, out, err) = run(bare.path(), &["sample", "--lines", "3"]);
    assert_eq!(
        (code, out.as_str(), err.as_str()),
        (Some(0), sample_text(3).as_str(), "")
    );
}

// Mutation that fails it: `sample` declared as a listed command, which puts the frame's fixture on
// the root's screen and among the answers of `what`.
#[test]
fn sample_is_on_no_usage_screen_and_in_no_answer_of_what() {
    let (_dir, root) = workspace(200);
    let (code, screen, _) = run(&root, &["--help"]);
    assert_eq!(code, Some(0));
    assert!(screen.contains("\n  more "), "{screen}");
    assert!(!screen.contains("sample"), "{screen}");
    let (_, answer, _) = run(&root, &[
        "what",
        "--no-mock",
        "sample",
        "numbered",
        "lines",
        "choices",
    ]);
    assert!(!answer.contains("homma sample"), "{answer}");
    // the control: a listed verb of the same words is an answer
    let (_, answer, _) = run(&root, &[
        "what",
        "--no-mock",
        "rest",
        "answer",
        "kept",
        "number",
    ]);
    assert!(answer.contains("homma more"), "{answer}");
}
