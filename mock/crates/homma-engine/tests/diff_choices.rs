//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the short form of `homma diff` offers, each run by a shell as it is printed: a hunk, the whole
//! and an abstract made by a stand-in for the small model.

#![cfg(unix)]

mod support;

use std::os::unix::fs::symlink;
use std::path::PathBuf;

use support::changes::{ABSTRACT, ONE_HUNK, Repo, WHOLE, lines, offered, typed};
use support::git_in;

/// A file of forty lines changed at its second, its twentieth and its last.
fn three_hunks(cap: usize, more: &str) -> Repo {
    let repo = Repo::with(cap, more);
    let text = lines("line", 40);
    repo.commit(&[("a file", &text)]);
    let changed = text
        .replacen("2 line", "two", 1)
        .replacen("20 line", "twenty\nand a line more\nand another", 1)
        .replacen("40 line", "forty", 1);
    repo.write("a file", &changed);
    repo
}

/// The patch `out` applied to the last commit's `a file`, and what it is then.
fn applied(repo: &Repo, out: &str) -> String {
    let patch = repo.dir.path().join("patch");
    std::fs::write(&patch, out).unwrap();
    let clean = repo.dir.path().join("clean");
    let _ = std::fs::remove_dir_all(&clean);
    git_in(repo.dir.path(), &["clone", "-q", "repo", "clean"]);
    git_in(&clean, &["apply", patch.to_str().unwrap()]);
    std::fs::read_to_string(clean.join("a file")).unwrap()
}

// Mutation that fails it: the place of another hunk offered, a line a shell reads as other words, or a
// hunk printed without the headers a patch has.
#[test]
fn the_hunk_offered_is_the_largest_and_is_a_patch_of_it() {
    let repo = three_hunks(150, "");
    let out = repo.printed(&["a file"]);
    let line = offered(&out, ONE_HUNK).unwrap_or_else(|| panic!("{out}"));
    assert_eq!(line, "homma diff '--hunk=a file:17' 'a file'");
    let (code, hunk, err) = typed(&repo.root, line);
    assert_eq!((code, err.as_str()), (Some(0), ""));
    let text = applied(&repo, &hunk);
    assert!(
        text.contains("\n2 line\n") && text.contains("\ntwenty\n"),
        "{text}"
    );
    assert!(text.ends_with("40 line\n"), "{text}");
}

// Mutation that fails it: the last place asked for taken for all of them, or each hunk under headers of
// its own.
#[test]
fn two_hunks_of_a_file_are_one_patch() {
    let repo = three_hunks(4000, "");
    let out = repo.printed(&["--hunk", "a file:39", "--hunk", "a file:1"]);
    assert_eq!(out.matches("diff --git").count(), 1, "{out}");
    let text = applied(&repo, &out);
    assert!(
        text.starts_with("1 line\ntwo\n") && text.ends_with("\nforty\n"),
        "{text}"
    );
    assert!(text.contains("\n20 line\n"), "{text}");
}

// Mutation that fails it: a place that begins no hunk answered with nothing, or with the nearest.
#[test]
fn a_place_that_begins_no_hunk_is_refused_with_those_there_are() {
    let repo = three_hunks(4000, "");
    let said = repo.refused(1, &["--hunk", "a file:17", "--hunk", "a file:18"]);
    assert_eq!(
        said,
        "homma: no hunk begins at a file:18: the nearest of the file are a file:17, a file:1, a \
         file:39\n"
    );
    let said = repo.refused(1, &["--hunk", "b:1"]);
    assert_eq!(
        said,
        "homma: no hunk begins at b:1: the change has none in such a file, and its files are a file\n"
    );
}

// Mutation that fails it: one of the two sections given alone, which does not apply.
#[test]
fn a_place_in_a_file_of_another_type_gives_both_its_sections() {
    let repo = Repo::new(4000);
    repo.commit(&[("a file", "text\n"), ("b", "x\n")]);
    std::fs::remove_file(repo.root.join("a file")).unwrap();
    symlink("b", repo.root.join("a file")).unwrap();
    for place in ["a file:0", "a file:1"] {
        let out = repo.printed(&["--hunk", place]);
        // read through the link
        assert_eq!(applied(&repo, &out), "x\n", "{place}");
    }
}

// Mutation that fails it: a name with a control character in it printed as it is, over two lines.
#[test]
fn a_name_that_would_break_a_line_is_written_escaped_and_taken_so() {
    let repo = Repo::new(150);
    repo.commit(&[("a\nb", "one\n"), ("a\\nb", "one\n")]);
    repo.write("a\\nb", "2\n");
    repo.write("a\nb", &("two\n".to_string() + &lines("line", 40)));
    let out = repo.printed(&[]);
    assert!(
        out.contains("\na\\u{a}b +41 -1\n  a\\u{a}b:1 +41 -1 one\n"),
        "{out}"
    );
    // another file, whose name is what the first is written as
    assert!(out.contains("\na\\\\nb +1 -1\n"), "{out}");
    let (code, hunk, _) = typed(&repo.root, offered(&out, ONE_HUNK).unwrap());
    assert_eq!(code, Some(0));
    assert!(hunk.starts_with("diff --git \"a/a\\nb\" "), "{hunk}");
}

// Mutation that fails it: the whole offered as the short form again, or a part of it lost between the
// calls that take it up.
#[test]
fn the_whole_is_the_patch_over_the_calls_that_take_it_up() {
    let repo = three_hunks(150, "");
    let out = repo.printed(&[]);
    let mut line = offered(&out, WHOLE).unwrap().to_string();
    let mut whole = String::new();
    loop {
        let (code, out, err) = typed(&repo.root, &line);
        assert_eq!(code, Some(0), "{err}");
        whole.push_str(&out);
        match err.trim_end().split_once("the rest: ") {
            Some((_, rest)) => line = rest.to_string(),
            None => break,
        }
    }
    assert_eq!(whole, repo.git(&["diff", "--abbrev=12"]) + "\n");
}

// Mutation that fails it: the change offered again as the one of the working tree.
#[test]
fn what_is_offered_is_of_the_change_that_was_asked_for() {
    let repo = three_hunks(150, "");
    let commit = repo.commit(&[]);
    for change in [&["--commit", "HEAD"][..], &["--range", "HEAD~1..HEAD"]] {
        let out = repo.printed(change);
        for gives in [ONE_HUNK, WHOLE] {
            let (code, out, _) = typed(&repo.root, offered(&out, gives).unwrap());
            assert_eq!(code, Some(0));
            assert!(
                out.starts_with("diff --git \"a/a file\"")
                    || out.starts_with("diff --git a/a file")
            );
        }
    }
    assert_eq!(repo.printed(&[]), "no change\n", "{commit} is the last");
}

/// A stand-in for the model that writes down each call and answers with a line, or fails where the
/// file `fails` is there.
fn model(dir: &std::path::Path) -> (PathBuf, String) {
    let at = dir.join("model");
    let calls = dir.join("calls");
    homma_fixture::script(
        &at,
        &format!(
            "#!/bin/sh\ncat > {asked}\necho call >> {calls}\n[ -e {fails} ] && exit 3\nprintf '%s\\n' \
             '{{\"is_error\":false,\"result\":\"- a_file:17: twenty is written out\"}}'\n",
            asked = dir.join("asked").display(),
            calls = calls.display(),
            fails = dir.join("fails").display(),
        ),
        0o755,
    );
    let table = format!(
        "\n[summary]\nenabled = true\ncommand = \"{}\"\n",
        at.display()
    );
    (calls, table)
}

// Mutation that fails it: an abstract made again for a patch that has one, or one patch's given for
// another.
#[test]
fn an_abstract_is_offered_where_the_pass_is_on_and_made_once_for_a_patch() {
    let dir = tempfile::tempdir().unwrap();
    let (calls, table) = model(dir.path());
    let made = || std::fs::read_to_string(&calls).map_or(0, |text| text.lines().count());
    let repo = three_hunks(150, &table);
    let out = repo.printed(&[]);
    let line = offered(&out, ABSTRACT).unwrap_or_else(|| panic!("{out}"));
    assert_eq!(made(), 0, "none is made unasked");
    for (kept, calls) in [("made now", 1), ("kept from before", 1)] {
        let (code, out, err) = typed(&repo.root, line);
        assert_eq!(
            (code, out.as_str()),
            (Some(0), "> - a_file:17: twenty is written out\n")
        );
        assert!(err.starts_with("homma: an abstract of patch "), "{err}");
        assert!(
            err.ends_with(&format!(", {kept}\n")) && err.lines().count() == 1,
            "{err}"
        );
        assert_eq!(made(), calls);
    }
    let asked = std::fs::read_to_string(dir.path().join("asked")).unwrap();
    assert!(
        asked.contains("+twenty"),
        "the patch is what it is made of: {asked}"
    );
    assert!(repo.root.join(".git/homma/diff").is_dir());

    repo.write("a file", "another\n");
    let (code, _, err) = typed(&repo.root, line);
    assert_eq!((code, made()), (Some(0), 2), "{err}");

    let off = three_hunks(150, "");
    assert_eq!(offered(&off.printed(&[]), ABSTRACT), None);
}

// Mutation that fails it: nothing given where there is no abstract, a failed call's kept, or the exit
// of a failure.
#[test]
fn the_short_form_stands_in_for_an_abstract_there_is_none_of() {
    let dir = tempfile::tempdir().unwrap();
    let (calls, table) = model(dir.path());
    let fails = dir.path().join("fails");
    std::fs::write(&fails, "").unwrap();
    let on = three_hunks(150, &table);
    let off = three_hunks(150, "");
    for (repo, why) in [(&on, "failed"), (&off, "turns the summarising pass on")] {
        let (code, out, err) = repo.diff(&["--abstract"]);
        assert_eq!(code, Some(0));
        assert!(out.starts_with("short form of patch "), "{out}");
        assert!(err.starts_with("homma: there is no abstract: "), "{err}");
        assert!(err.contains(why) && !err.contains("whole"), "{err}");
    }
    std::fs::remove_file(fails).unwrap();
    let (_, out, _) = on.diff(&["--abstract"]);
    assert_eq!(out, "> - a_file:17: twenty is written out\n");
    assert_eq!(std::fs::read_to_string(calls).unwrap().lines().count(), 2);

    // one is kept now, and the pass is off
    let manifest = std::fs::read_to_string(on.root.join("homma.toml")).unwrap();
    let turned_off = dir.path().join("off.toml");
    std::fs::write(
        &turned_off,
        manifest.replace("enabled = true", "enabled = false"),
    )
    .unwrap();
    let out = support::bin()
        .current_dir(&on.root)
        .arg("--config")
        .arg(&turned_off)
        .args(["diff", "--abstract"])
        .output()
        .unwrap();
    assert!(out.stdout.starts_with(b"short form of patch "), "{out:?}");
}

// Mutation that fails it: no more hunks taken than a flag given many times has elsewhere.
#[test]
fn as_many_hunks_are_given_as_a_change_has() {
    let repo = Repo::new(8000);
    let text = lines("line", 400);
    repo.commit(&[("a", &text)]);
    let changed: Vec<String> = (1 ..= 400)
        .map(|at| if at % 20 == 10 { "x".to_string() } else { format!("{at} line") })
        .collect();
    repo.write("a", &(changed.join("\n") + "\n"));
    let places: Vec<String> = (0 .. 20)
        .map(|at| format!("--hunk=a:{}", at * 20 + 7))
        .collect();
    let places: Vec<&str> = places.iter().map(String::as_str).collect();
    let all = repo.printed(&["--whole"]);
    assert_eq!(all.matches("\n@@ ").count(), 20, "{all}");
    assert_eq!(repo.printed(&places), all);
}

// Mutation that fails it: every hunk in the document of one, or the reason there is no abstract said on
// standard error alone.
#[test]
fn a_choice_under_json_is_a_document_of_what_was_chosen() {
    let dir = tempfile::tempdir().unwrap();
    let (_, table) = model(dir.path());
    let on = three_hunks(4000, &table);
    let json = |repo: &Repo, args: &[&str]| -> serde_json::Value {
        let out = support::bin()
            .current_dir(&repo.root)
            .args(["--output", "json", "diff"])
            .args(args)
            .output()
            .unwrap();
        assert_eq!(
            (out.status.code(), out.stderr.as_slice()),
            (Some(0), &b""[..])
        );
        serde_json::from_slice(&out.stdout).unwrap()
    };
    let whole = json(&on, &[]);
    let one = json(&on, &["--hunk", "a file:17"]);
    assert_eq!(whole["files"][0]["hunks"].as_array().unwrap().len(), 3);
    assert_eq!(
        one["files"][0]["hunks"],
        serde_json::json!([whole["files"][0]["hunks"][1]])
    );
    assert_eq!(
        json(&on, &["--abstract"]),
        serde_json::json!({
            "patch": whole["patch"], "abstract": "- a_file:17: twenty is written out",
        })
    );
    let none = json(&three_hunks(4000, ""), &["--abstract"]);
    assert!(
        none["note"]
            .as_str()
            .unwrap()
            .starts_with("there is no abstract")
    );
    assert_eq!(none["abstract"], serde_json::Value::Null);
}

// Mutation that fails it: every hunk named on the line of a slip.
#[test]
fn a_slip_of_a_place_is_told_the_nearest_few_and_how_many_more_there_are() {
    let repo = Repo::new(4000);
    let text = lines("line", 200);
    repo.commit(&[("a", &text)]);
    let changed: String = text
        .lines()
        .enumerate()
        .map(|(at, line)| if at % 20 == 10 { "x\n".to_string() } else { format!("{line}\n") })
        .collect();
    repo.write("a", &changed);
    let said = repo.refused(1, &["--hunk", "a:69"]);
    assert_eq!(
        said,
        "homma: no hunk begins at a:69: the nearest of the file are a:68, a:88, a:48, a:108, a:28 \
         and 5 more\n"
    );
}
