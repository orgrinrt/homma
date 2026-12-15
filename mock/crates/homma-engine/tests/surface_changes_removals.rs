//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface changes` over what a seat may lose: a removal row added, taken out or changed, a
//! class gaining or losing a removal in `removes` or `keeps`, and a change of `[start] removal_roots`
//! or `floor_programs` are listed by id, with no path shown; and `--check` refuses a message without
//! them. Every run is handed a home of its own under the fixture.

mod support;

use std::path::Path;

use support::seats::{put, run_git, text};
use support::surface::{BLESSING, blessed, over_in, present};

/// The home a run over `root` is handed, a path of its own beside the fixture, never under it: the
/// check refuses a removal inside the content repository, and the path is never made.
fn home(root: &Path) -> String {
    let name = root.file_name().unwrap().to_string_lossy();
    root.with_file_name(format!("{name}-home"))
        .display()
        .to_string()
}

/// `rows` written as the file of removals and a class that gives them, committed.
fn commit(root: &Path, rows: &str) {
    put(root, "registry/removals.toml", rows);
    run_git(root, &["add", "registry/removals.toml"]);
    run_git(root, &["commit", "-qm", "the removals"]);
}

/// `homma.toml` with `[start]` as `start`, committed.
fn commit_start(root: &Path, start: &str) {
    let manifest = std::fs::read_to_string(root.join("homma.toml")).unwrap();
    // The table written before is taken out, up to the blank line that ends it.
    let mut kept = Vec::new();
    let mut skipping = false;
    for line in manifest.lines() {
        if line == "[start]" {
            skipping = true;
        }
        if skipping && line.is_empty() {
            skipping = false;
            continue;
        }
        if !skipping {
            kept.push(line);
        }
    }
    let plain = kept
        .join("\n")
        .replace("[surface]\n", &format!("{start}\n[surface]\n"));
    put(root, "homma.toml", &plain);
    run_git(root, &["commit", "-qam", "the start"]);
}

/// A removal row of `id` with `path` and `limit`.
fn removal(id: &str, path: &str, limit: u32) -> String {
    format!(
        "[[removal]]\nid = \"{id}\"\ndescription = \"d\"\npaths = [\"{path}\"]\nlimit = {limit}\n\n"
    )
}

/// A class `cleaner` removing `removes` and keeping `keeps`.
fn class(removes: &[&str], keeps: &[&str]) -> String {
    let list = |ids: &[&str]| {
        let quoted: Vec<String> = ids.iter().map(|i| format!("\"{i}\"")).collect();
        format!("[{}]", quoted.join(", "))
    };
    format!(
        "[[seat_class]]\nid = \"cleaner\"\ndescription = \"d\"\nremoves = {}\nkeeps = {}\n\n",
        list(removes),
        list(keeps)
    )
}

/// `homma surface changes <args>` over `root` with a home of its own, which must succeed.
fn listed_with(root: &Path, args: &[&str]) -> String {
    let home = home(root);
    let out = over_in(root, args, &[("HOME", home.as_str())]);
    assert!(out.status.success(), "{}", text(&out));
    text(&out)
}

/// `homma surface changes HEAD~1..HEAD` over `root`.
fn listed(root: &Path) -> String {
    listed_with(root, &["changes", "HEAD~1..HEAD"])
}

/// The lines of `said` that name the row `id`.
fn lines_of<'a>(said: &'a str, id: &str) -> Vec<&'a str> {
    said.lines()
        .filter(|l| l.contains(&format!("`{id}`")))
        .collect()
}

const ROOTS: &str = "[start]\nremoval_roots = [\"~/scratch\"]\n";

#[test]
fn changes_lists_a_removal_row_added_taken_out_and_changed_by_its_id_and_no_path() {
    // Mutation: a listing that reads no removal row lists nothing; one that lists a row whose paths
    // and limit are the same lists `same`; one that prints a path fails the last assertion.
    let d = present();
    commit_start(d.path(), ROOTS);
    commit(
        d.path(),
        &[
            removal("same", "~/scratch/same", 5),
            removal("slower", "~/scratch/slower", 5),
            removal("moves", "~/scratch/moves", 5),
            removal("gone", "~/scratch/gone", 5),
        ]
        .concat(),
    );
    commit(
        d.path(),
        &[
            removal("same", "~/scratch/same", 5),
            removal("slower", "~/scratch/slower", 9),
            removal("moves", "~/scratch/elsewhere", 5),
            removal("fresh", "~/scratch/fresh", 5),
        ]
        .concat(),
    );
    let said = listed(d.path());
    assert!(lines_of(&said, "same").is_empty(), "{said}");
    let slower = lines_of(&said, "slower");
    assert_eq!(slower.len(), 1, "{said}");
    assert!(
        slower[0].contains("limit 5 to 9")
            || slower[0].contains("limit") && slower[0].contains("9"),
        "{said}"
    );
    let moves = lines_of(&said, "moves");
    assert_eq!(moves.len(), 1, "{said}");
    assert!(moves[0].contains("paths changed"), "{said}");
    let gone = lines_of(&said, "gone");
    assert!(gone.len() == 1 && gone[0].contains("taken out"), "{said}");
    let fresh = lines_of(&said, "fresh");
    assert!(fresh.len() == 1 && fresh[0].contains("added"), "{said}");
    assert!(!said.contains("scratch"), "no path is shown: {said}");
}

#[test]
fn changes_lists_a_class_gaining_or_losing_a_removal_in_removes_and_in_keeps() {
    // Mutation: a listing that reads `removes` alone lists no keep; one that reads the class's lists
    // as one set lists a move from `removes` to `keeps` as nothing.
    let d = present();
    commit_start(d.path(), ROOTS);
    let rows = [removal("a", "~/scratch/a", 5), removal("b", "~/scratch/b", 5)].concat();
    commit(d.path(), &[rows.clone(), class(&["a"], &[])].concat());
    commit(d.path(), &[rows, class(&[], &["a"])].concat());
    let said = listed(d.path());
    let of_a = lines_of(&said, "a");
    assert_eq!(of_a.len(), 2, "{said}");
    assert!(
        of_a.iter()
            .any(|l| l.contains("`cleaner`") && l.contains("removes") && l.contains("taken out")),
        "{said}"
    );
    assert!(
        of_a.iter()
            .any(|l| l.contains("`cleaner`") && l.contains("keeps") && l.contains("added")),
        "{said}"
    );
    assert!(lines_of(&said, "b").is_empty(), "{said}");
}

#[test]
fn changes_lists_a_change_of_the_roots_and_of_the_floor_programs_and_shows_neither() {
    // Mutation: a listing that reads neither key lists nothing; one that lists a key whose value is
    // the same lists both; one that prints a value fails the last assertion.
    let d = present();
    commit_start(
        d.path(),
        "[start]\nremoval_roots = [\"~/scratch\"]\nfloor_programs = [\"sh\"]\n",
    );
    commit_start(
        d.path(),
        "[start]\nremoval_roots = [\"~/scratch\", \"~/cache\"]\nfloor_programs = [\"sh\"]\n",
    );
    let said = listed(d.path());
    assert!(said.contains("`[start] removal_roots` changed"), "{said}");
    assert!(!said.contains("floor_programs"), "{said}");
    commit_start(
        d.path(),
        "[start]\nremoval_roots = [\"~/scratch\", \"~/cache\"]\nfloor_programs = [\"sh\", \"zzprog\"]\n",
    );
    let said = listed(d.path());
    assert!(said.contains("`[start] floor_programs` changed"), "{said}");
    assert!(!said.contains("removal_roots"), "{said}");
    assert!(
        !said.contains("zzprog") && !said.contains("cache"),
        "{said}"
    );
}

#[test]
fn changes_check_refuses_a_message_without_the_list_of_a_removal_and_passes_one_with_it() {
    // Mutation: a check that reads no removal row passes the message without the list.
    let d = blessed();
    commit_start(d.path(), ROOTS);
    commit(d.path(), &removal("r", "~/scratch/r", 5));
    put(
        d.path(),
        "registry/removals.toml",
        &removal("r", "~/scratch/r", 9),
    );
    run_git(d.path(), &["add", "registry/removals.toml"]);
    let home = home(d.path());
    let without = {
        let file = d.path().join(".git/MESSAGE");
        std::fs::write(&file, format!("feat: slow a removal\n\n{BLESSING}\n")).unwrap();
        over_in(
            d.path(),
            &["changes", "--check", file.to_str().unwrap()],
            &[("HOME", home.as_str())],
        )
    };
    assert!(!without.status.success(), "{}", text(&without));
    assert!(text(&without).contains("`r`"), "{}", text(&without));
    let owed = listed_with(d.path(), &["changes"]);
    let file = d.path().join(".git/MESSAGE");
    std::fs::write(&file, format!("feat: slow a removal\n\n{owed}")).unwrap();
    let with = over_in(
        d.path(),
        &["changes", "--check", file.to_str().unwrap()],
        &[("HOME", home.as_str())],
    );
    assert!(with.status.success(), "{}", text(&with));
}

#[test]
fn changes_refuses_a_side_whose_removal_lies_under_no_root_as_a_start_would() {
    // A commit holding a removal the check refuses is refused as a start would refuse it, so no
    // blessed commit carries what no start accepts. Mutation: a side read with no roots lists the
    // removal and exits 0.
    let d = present();
    commit(d.path(), &removal("r", "~/scratch/r", 5));
    let home = home(d.path());
    let out = over_in(d.path(), &["changes", "HEAD~1..HEAD"], &[(
        "HOME",
        home.as_str(),
    )]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("`r`"), "{}", text(&out));
    // The control: with the root set, the same row lists.
    commit_start(d.path(), ROOTS);
    let said = listed_with(d.path(), &["changes", "HEAD~2..HEAD"]);
    assert!(
        lines_of(&said, "r").iter().any(|l| l.contains("added")),
        "{said}"
    );
}
