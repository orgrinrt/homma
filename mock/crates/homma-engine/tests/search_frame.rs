//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A long answer of `homma search` through the binary: cut at the cap and taken up by `homma more`, for
//! the hits of the indexes, the places of a citation and the lines of files, and where its rest is kept.
#![cfg(feature = "search")]

mod support;

use std::path::Path;

use muisti::Corpus;
use support::corpus::index;
use support::{bin, clone_at, git_in, minimal_config_toml};

/// How many documents hold the word asked, each of a name that folds to the one step `lit`.
const DOCUMENTS: usize = 20;

/// The manifest at `root`, which cuts an answer at `cap` bytes.
fn capped(root: &Path, cap: usize) {
    followed(root, &format!("[more]\ncap_bytes = {cap}"));
}

/// A workspace whose one corpus holds [`DOCUMENTS`] documents, and which cuts at `cap` bytes.
fn workspace(cap: usize) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    clone_at(d.path(), ".", None);
    capped(d.path(), cap);
    let notes = d.path().join("notes");
    std::fs::create_dir_all(notes.join(".muisti")).unwrap();
    std::fs::write(notes.join("muisti.toml"), "").unwrap();
    std::fs::write(notes.join(".gitignore"), ".muisti/\n").unwrap();
    for i in 0 .. DOCUMENTS {
        std::fs::write(
            notes.join(format!("lit.{i:02}.md")),
            format!("# Lantern {i}\n\nThe lantern of pier {i}.\n"),
        )
        .unwrap();
    }
    git_in(d.path(), &["add", "notes"]);
    index(&notes, &Corpus::new(&notes));
    d
}

/// The manifest at `root` with `more` after it.
fn followed(root: &Path, more: &str) {
    std::fs::write(
        root.join("homma.toml"),
        format!("{}\n{more}\n", minimal_config_toml()),
    )
    .unwrap();
}

/// What a run in `here` gave: its exit, and what it printed on each stream.
fn run(here: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = bin().args(args).current_dir(here).output().unwrap();
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// The words after `homma` in the call the one line `err` prints for the rest.
fn typed(err: &str) -> Vec<&str> {
    assert_eq!(err.lines().count(), 1, "one line says the cut: {err}");
    err.trim_end()
        .split_once(" bytes; the rest: homma ")
        .unwrap_or_else(|| panic!("not the line of a cut: {err}"))
        .1
        .split(' ')
        .collect()
}

/// The number that call names the rest by, which is its last word.
fn number(err: &str) -> &str {
    typed(err).pop().unwrap()
}

/// How many rests the repository at `root` keeps.
fn kept(root: &Path) -> usize {
    std::fs::read_dir(root.join(".git/homma/more")).map_or(0, |read| {
        read.flatten()
            .filter(|e| e.file_name().to_string_lossy().parse::<u64>().is_ok())
            .count()
    })
}

/// `text` less the lines of the indexes, which say how long ago a file was written.
fn timeless(text: &str) -> &str {
    text.split("INDEXES").next().unwrap()
}

/// A question of the indexes, and one that is a citation of as many places.
const ASKED: [&[&str]; 2] = [&["search", "--limit", "20", "lantern"], &["search", "notes::lit"]];

// Mutation that fails it: either answer printed beside the frame, a part of it printed on past the cut, or
// a rest kept that is not what was left out.
#[test]
fn hits_and_the_places_of_a_citation_are_cut_at_the_cap_and_the_rest_is_taken_up() {
    let d = workspace(1_000_000);
    for args in ASKED {
        capped(d.path(), 1_000_000);
        let (exit, whole, err) = run(d.path(), args);
        // THE CONTROL: under a cap it does not reach, all of it is printed and nothing is said.
        assert_eq!((exit, err.as_str()), (Some(0), ""), "{args:?}");
        assert_eq!(whole.matches("lit.").count(), DOCUMENTS, "{whole}");

        capped(d.path(), 300);
        let (exit, head, err) = run(d.path(), args);
        assert_eq!(exit, Some(0), "{args:?}: {err}");
        assert!(head.len() <= 300 && head.ends_with('\n'), "{head:?}");
        let (exit, rest, said) = run(d.path(), &["more", number(&err), "--all"]);
        assert_eq!((exit, said.as_str()), (Some(0), ""));
        let read = format!("{head}{rest}");
        assert_eq!(timeless(&read), timeless(&whole), "{args:?}");
        assert_eq!(read.contains("INDEXES"), whole.contains("INDEXES"));
    }
}

// Mutation that fails it: the document cut as a text is, its rest kept, its form changed, or a table read
// for a cut that is never made.
#[test]
fn a_long_document_of_json_is_whole_and_nothing_is_kept() {
    let d = workspace(300);
    let whole = |here: &Path, args: &[&str], key: &str, holds: usize| {
        let line = [&["--output", "json"], args].concat();
        let (exit, out, err) = run(here, &line);
        assert_eq!((exit, err.as_str()), (Some(0), ""), "{args:?}");
        let read: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(read[key].as_array().unwrap().len(), holds, "{out}");
        assert!(out.starts_with("{\n  \"question\": "), "{out}");
        assert!(out.ends_with("\n}\n"), "{out}");
    };
    let away = tempfile::tempdir().unwrap();
    many(away.path());
    let files = [&["--dir", d.path().to_str().unwrap()], &FILES[..]].concat();
    for more in ["[more]\ncap_bytes = 300", "[more]\ncap_bytes = \"far\""] {
        followed(d.path(), more);
        for (args, key) in ASKED.into_iter().zip(["hits", "places"]) {
            whole(d.path(), args, key, DOCUMENTS);
        }
        whole(away.path(), &files, "hits", 150);
    }
    // A question of files needs nothing of a manifest, so one that does not read is no matter to it.
    followed(d.path(), "content_repo = 7");
    whole(away.path(), &files, "hits", 150);
    let (exit, out, err) = run(away.path(), &files);
    assert!(
        exit != Some(0) && out.is_empty() && err.contains("homma.toml"),
        "{err}"
    );
    assert_eq!(kept(d.path()), 0);
}

// Mutation that fails it: the answer handed to the frame with nothing said of its summary, which prints
// neither the summary nor the hits.
#[cfg(unix)]
#[test]
fn a_summary_stands_in_the_place_of_the_hits() {
    let space = support::reading::Space::new();
    let notes = space.root.join("notes");
    std::fs::create_dir_all(notes.join(".muisti")).unwrap();
    std::fs::write(notes.join(".gitignore"), ".muisti/\n").unwrap();
    space.write("notes/muisti.toml", "");
    space.holds("notes/lit.md", "# Lantern\n\nThe lantern of the pier.\n");
    index(&notes, &Corpus::new(&notes));
    let read = |args: &[&str]| {
        let said = space.run(&space.root, args);
        assert_eq!(said.code, Some(0), "{said:?}");
        if said.err.is_empty() {
            return said.out;
        }
        let rest = space.run(&space.root, &["more", number(&said.err), "--all"]);
        said.out + &rest.out
    };
    let answer = read(&["search", "--summarise", "lantern"]);
    let quoted: String = support::reading::SUMMARY
        .lines()
        .map(|line| format!("> {line}\n"))
        .collect();
    assert!(answer.starts_with(&quoted), "{answer}");
    assert!(
        !answer.contains("lit.md:") && answer.contains("INDEXES"),
        "{answer}"
    );
    // THE CONTROL: with no summary asked the hit is there.
    let answer = read(&["search", "lantern"]);
    assert!(
        answer.contains("lit.md:1") && !answer.contains("> "),
        "{answer}"
    );
}

// Mutation that fails it: the frame's own exit given as the search's.
#[test]
fn a_search_with_no_index_to_ask_exits_one_whether_it_is_cut_or_not() {
    let d = workspace(1_000_000);
    std::fs::remove_dir_all(d.path().join("notes/.muisti")).unwrap();
    for (cap, lines) in [(1_000_000, 0), (40, 1)] {
        capped(d.path(), cap);
        let (exit, out, err) = run(d.path(), &["search", "lantern"]);
        assert_eq!((exit, err.lines().count()), (Some(1), lines), "{err}");
        assert!(out.starts_with("no index could be asked"), "{out}");
    }
}

/// Lines of files at `dir` that are together over two caps where none is set, 150 of them.
fn many(dir: &Path) {
    std::fs::create_dir_all(dir.join("deep")).unwrap();
    let line = format!("a lantern {}\n", "x".repeat(180));
    std::fs::write(dir.join("many.md"), line.repeat(150)).unwrap();
}

/// The search of them.
const FILES: [&str; 4] = ["search", "--limit", "150", "lantern"];

// Mutation that fails it: the lines of files printed beside the frame, or their rest kept where a call from
// another directory of the clone does not look.
#[test]
fn a_long_answer_with_no_workspace_is_kept_in_the_repository_it_is_asked_in() {
    let d = tempfile::tempdir().unwrap();
    clone_at(d.path(), ".", None);
    many(d.path());
    let (exit, head, err) = run(d.path(), &FILES);
    assert_eq!(exit, Some(0), "{err}");
    let (exit, rest, _) = run(&d.path().join("deep"), &["more", number(&err), "--all"]);
    assert_eq!(exit, Some(0));
    let lines = |text: &str| text.lines().filter(|l| l.starts_with("many.md:")).count();
    assert_eq!(lines(&head) + lines(&rest), 150);
    assert!(lines(&head) > 0 && lines(&rest) > 0);
    assert_eq!(kept(d.path()), 1);
}

// Mutation that fails it: the rest dropped where nothing keeps it, or the whole of it printed in silence.
#[test]
fn a_long_answer_in_no_repository_is_whole_and_one_line_says_why() {
    let d = tempfile::tempdir().unwrap();
    many(d.path());
    let (exit, out, err) = run(d.path(), &FILES);
    assert_eq!(exit, Some(0));
    assert_eq!(out.matches("many.md:").count(), 150);
    assert_eq!(err.lines().count(), 1, "{err}");
    assert!(
        err.starts_with("homma: nothing is cut, since nothing can be kept: "),
        "{err}"
    );
}

// Mutation that fails it: the rest kept in the repository the question is asked in, where `homma more` of
// the workspace does not look, or the workspace's own cap not read.
#[test]
fn a_question_of_files_outside_a_workspace_that_is_found_keeps_its_rest_in_the_workspace() {
    let (ws, away) = (workspace(300), tempfile::tempdir().unwrap());
    clone_at(away.path(), ".", None);
    many(away.path());
    let dir = ws.path().to_str().unwrap();
    let (exit, head, err) = run(away.path(), &[&["--dir", dir], &FILES[..]].concat());
    assert_eq!(exit, Some(0), "{err}");
    assert!(
        head.starts_with("asked of the files under ") && head.len() <= 300,
        "{head}"
    );
    assert_eq!((kept(ws.path()), kept(away.path())), (1, 0));
    // The line of the cut names the workspace, so it is typed here as it is printed.
    let (exit, rest, said) = run(away.path(), &[&typed(&err)[..], &["--all"]].concat());
    assert_eq!(exit, Some(0), "{said}");
    assert_eq!(format!("{head}{rest}").matches("many.md:").count(), 150);
    // THE CONTROL: without the flag it names, nothing is found from here.
    let (exit, _, said) = run(away.path(), &["more", number(&err)]);
    assert_eq!(exit, Some(1));
    assert!(said.contains("nothing is kept under"), "{said}");

    followed(ws.path(), "[more]\ncap_bytes = \"far\"");
    let (exit, out, err) = run(away.path(), &[&["--dir", dir], &FILES[..]].concat());
    assert_ne!(exit, Some(0));
    assert!(out.is_empty() && err.contains("[more]"), "{err}");
}
