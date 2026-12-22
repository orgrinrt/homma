//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The removal kind: its rows as read, what a seat's classes add up to of them, and the refusals the
//! check makes of a removal by its shape, by what it meets and by what a keep names. The check is
//! pure over the facts it is handed, so no test here touches a path.

use std::path::{Path, PathBuf};

use homma_api::Workspace;
use homma_org::seats::{self, ComposedSeat, Content, SeatOf};

use super::put;
use super::start_check::{class, repo, seat};

/// The facts a check of a removal reads, as the engine hands them to the content.
struct Facts {
    roots:  Option<Vec<String>>,
    home:   Option<PathBuf>,
    config: Option<PathBuf>,
    places: Vec<PathBuf>,
}

impl Facts {
    /// A home, roots under it and beside the content repository's directory, a configuration directory
    /// and a place's file, none of which is on disk.
    fn new(content_parent: &Path) -> Self {
        Self {
            roots:  Some(vec![
                "~/scratch".to_string(),
                content_parent.display().to_string(),
            ]),
            home:   Some(PathBuf::from("/home/glade")),
            config: Some(content_parent.join("host-config")),
            places: vec![content_parent.join("place-dir").join("settings.json")],
        }
    }
}

/// A removal row of `id`, holding `paths`, with the `limit` written.
fn removal(id: &str, paths: &[&str], limit: &str) -> String {
    let list: Vec<String> = paths.iter().map(|p| format!("\"{p}\"")).collect();
    format!(
        "[[removal]]\nid = \"{id}\"\ndescription = \"d\"\npaths = [{}]\nlimit = {limit}\n",
        list.join(", ")
    )
}

/// The check over the rows `rows` makes of the content repository's directory, with `facts`.
fn checked_with(
    rows: impl Fn(&Path) -> String,
    facts: impl Fn(&Path) -> Facts,
) -> Result<Vec<ComposedSeat>, Vec<String>> {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/rows.toml", &rows(d.path()));
    let facts = facts(d.path().parent().unwrap());
    let lines = |refused: Vec<seats::Refusal>| -> Vec<String> {
        refused.iter().map(|r| r.line().to_string()).collect()
    };
    let content = Content::new(d.path(), Vec::new())
        .removal_roots(facts.roots)
        .home(facts.home)
        .config_dir(facts.config)
        .place_files(facts.places);
    let loaded = seats::load(&content).map_err(lines)?;
    let ws =
        Workspace::parse("content_repo = \"git@example.invalid:someone/content.git\"\n").unwrap();
    seats::check(&loaded, &ws, &[]).map_err(lines)
}

/// The check over a seat `s` whose one class removes the one removal row of `paths`.
fn one_removal(paths: &[&str], limit: &str) -> Result<Vec<ComposedSeat>, Vec<String>> {
    checked_with(
        |_| {
            [removal("r", paths, limit), class("c", "removes = [\"r\"]"), seat("s", &["c"])]
                .concat()
        },
        Facts::new,
    )
}

/// The one line the check refuses `paths` with, which names every word of `words`.
fn refused_with(paths: &[&str], words: &[&str]) {
    let refused = one_removal(paths, "5").expect_err("refused");
    assert_eq!(refused.len(), 1, "one line: {refused:?}");
    for w in words {
        assert!(refused[0].contains(w), "`{w}` in {refused:?}");
    }
}

#[test]
fn a_removal_row_reads_with_its_paths_limit_and_description() {
    // Mutation: reading `limit` from the wrong field, or dropping the second path, fails the asserts.
    let d = tempfile::tempdir().unwrap();
    put(
        d.path(),
        "registry/rows.toml",
        &[
            removal("r", &["~/scratch/a", "/var/cache/b"], "9"),
            class("c", "removes = [\"r\"]\nkeeps = [\"r\"]"),
        ]
        .concat(),
    );
    let rows = seats::load(&Content::new(d.path(), Vec::new())).unwrap();
    let row = &rows.removals()["r"];
    assert_eq!(row.paths, ["~/scratch/a", "/var/cache/b"]);
    assert_eq!(row.limit, 9);
    assert_eq!(row.description, "d");
    assert_eq!(row.file, "registry/rows.toml");
    let class = &rows.classes()["c"];
    assert_eq!(class.removes, ["r"]);
    assert_eq!(class.keeps, ["r"]);
}

#[test]
fn a_removal_passes_under_the_home_and_under_a_root() {
    // The control of every refusal below: a path under the home's root and a path under the absolute
    // root, each naming nothing the check protects. Mutation: a check that refuses every path fails it.
    let result = checked_with(
        |root| {
            let under_root = format!("{}/scratch-x/a", root.parent().unwrap().display());
            [
                removal("r", &["~/scratch/cache", &under_root], "5"),
                class("c", "removes = [\"r\"]"),
                seat("s", &["c"]),
            ]
            .concat()
        },
        Facts::new,
    );
    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn a_path_under_no_root_is_refused() {
    // Mutation: comparing by string prefix instead of by level lets `~/scratch2` pass.
    refused_with(&["~/other/a"], &["`r`", "under no directory"]);
    refused_with(&["~/scratch2/a"], &["`r`", "under no directory"]);
    refused_with(&["/etc/a"], &["`r`", "under no directory"]);
}

#[test]
fn with_no_roots_every_path_is_refused() {
    // Mutation: reading an unset key as every directory lets the path pass.
    let refused = checked_with(
        |_| {
            [
                removal("r", &["~/scratch/a"], "5"),
                class("c", "removes = [\"r\"]"),
                seat("s", &["c"]),
            ]
            .concat()
        },
        |p| {
            Facts {
                roots: None,
                ..Facts::new(p)
            }
        },
    )
    .expect_err("refused");
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(refused[0].contains("`[start] removal_roots`") && refused[0].contains("unset"));
}

#[test]
fn a_path_with_a_dotdot_among_its_levels_is_refused() {
    // Mutation: normalising `..` away before the comparison lets `~/scratch/../other` pass as a path
    // under no root, and `~/scratch/../scratch/a` pass wholly.
    refused_with(&["~/scratch/../scratch/a"], &["`r`", "`..`"]);
    refused_with(&["~/scratch/a/.."], &["`r`", "`..`"]);
    // The control: a level that only begins with the two dots is an ordinary name.
    assert!(one_removal(&["~/scratch/..a"], "5").is_ok());
}

#[test]
fn a_path_holding_a_wildcard_is_refused_for_each_wildcard() {
    // Mutation: leaving one of the three characters out of the refusal lets it pass.
    for wildcard in ["*", "?", "["] {
        let path = format!("~/scratch/a{wildcard}b");
        refused_with(&[&path], &["`r`", "wildcard"]);
    }
}

#[test]
fn a_path_beginning_neither_tilde_slash_nor_slash_is_refused() {
    // Mutation: reading a relative path as under the home lets `scratch/a` pass.
    refused_with(&["scratch/a"], &["`r`", "begins neither"]);
    refused_with(&["~scratch/a"], &["`r`", "begins neither"]);
}

#[test]
fn a_limit_that_is_not_above_zero_is_refused() {
    // Mutation: comparing with `< 0` lets a limit of zero pass.
    for limit in ["0", "-3"] {
        let refused = one_removal(&["~/scratch/a"], limit).expect_err("refused");
        assert_eq!(refused.len(), 1, "{limit}: {refused:?}");
        assert!(
            refused[0].contains("`r`") && refused[0].contains("`limit`"),
            "{refused:?}"
        );
    }
    assert!(one_removal(&["~/scratch/a"], "1").is_ok());
}

#[test]
fn a_path_that_is_the_home_or_a_root_or_holds_one_is_refused() {
    // Mutation: refusing only an equal path lets a path that holds a root, `/`, pass.
    refused_with(&["~/"], &["`r`", "the home"]);
    refused_with(&["/home/glade"], &["`r`", "the home"]);
    refused_with(&["/home"], &["`r`", "holds the home"]);
    refused_with(&["~/scratch"], &["`r`", "a root"]);
    refused_with(&["/"], &["`r`", "holds"]);
    let refused = checked_with(
        |root| {
            let parent = root.parent().unwrap().display().to_string();
            [
                removal("r", &[&parent], "5"),
                class("c", "removes = [\"r\"]"),
                seat("s", &["c"]),
            ]
            .concat()
        },
        Facts::new,
    )
    .expect_err("refused");
    assert!(
        refused.len() == 1 && refused[0].contains("a root"),
        "{refused:?}"
    );
}

/// A case of the protected places: which place it is, the path the removal names given the
/// content repository's root, and the words the refusal holds.
type ProtectedCase<'a> = (&'a str, Box<dyn Fn(&Path) -> String + 'a>, &'a str);

#[test]
fn a_path_that_is_inside_or_holds_what_the_check_protects_is_refused_for_each_of_them() {
    // The protected places are the content repository's root, a repository row's directory, the
    // host's configuration directory and the file of a place. Each is met three ways: the path is
    // it, lies inside it, or holds it. Mutation: leaving one of the three ways, or one place, out of
    // the check lets that row of the matrix pass.
    let rows = |paths: Vec<String>| {
        move |root: &Path| {
            let _ = root;
            [
                repo(
                    "stash",
                    "git@example.invalid:glade/stash.git",
                    "directory = \"stash\"",
                ),
                removal(
                    "r",
                    &paths.iter().map(String::as_str).collect::<Vec<_>>(),
                    "5",
                ),
                class("c", "removes = [\"r\"]"),
                seat("s", &["c"]),
            ]
            .concat()
        }
    };
    let content = |p: &Path| p.display().to_string();
    let cases: Vec<ProtectedCase> = vec![
        (
            "the content repository's root",
            Box::new(|p| content(p)),
            "is the content",
        ),
        (
            "the content repository's root",
            Box::new(|p| format!("{}/x", content(p))),
            "lies inside the content",
        ),
        (
            "the content repository's root",
            Box::new(|p| content(p.parent().unwrap())),
            "a root",
        ),
        (
            "a repository's directory",
            Box::new(|p| format!("{}/stash", content(p))),
            "the repository `stash`",
        ),
        (
            "a repository's directory",
            Box::new(|p| format!("{}/stash/y", content(p))),
            "inside",
        ),
        (
            "the host's configuration directory",
            Box::new(|p| format!("{}/host-config", content(p.parent().unwrap()))),
            "configuration directory",
        ),
        (
            "the host's configuration directory",
            Box::new(|p| format!("{}/host-config/z", content(p.parent().unwrap()))),
            "inside the host's configuration",
        ),
        (
            "a place's file",
            Box::new(|p| format!("{}/place-dir/settings.json", content(p.parent().unwrap()))),
            "a file of a place",
        ),
        (
            "a place's file",
            Box::new(|p| format!("{}/place-dir", content(p.parent().unwrap()))),
            "holds a file of a place",
        ),
    ];
    for (what, path, words) in cases {
        let refused = checked_with(
            |root| rows(vec![path(root)])(root),
            |p| {
                Facts {
                    // The roots hold the content repository's own parent, so the path passes the root
                    // refusal and only the protection can refuse it.
                    roots: Some(vec![p.display().to_string()]),
                    ..Facts::new(p)
                }
            },
        );
        let refused = refused.expect_err(what);
        assert!(
            refused
                .iter()
                .any(|l| l.contains("`r`") && l.contains(words)),
            "{what}, {words}: {refused:?}"
        );
    }
}

#[test]
fn a_removal_that_is_inside_or_holds_a_kept_path_of_its_seat_is_refused_naming_both_rows() {
    // Mutation: checking equal paths alone lets the inside and the holding rows pass; checking every
    // keep of the rows, and not the seat's, refuses `other`, which keeps nothing here.
    let rows = |takes: &str| {
        [
            removal("takes", &[takes], "5"),
            removal("holds", &["~/scratch/keep/inner"], "5"),
            class("remover", "removes = [\"takes\"]"),
            class("keeper", "keeps = [\"holds\"]"),
            seat("pair", &["remover", "keeper"]),
            seat("alone", &["remover"]),
        ]
        .concat()
    };
    for (takes, how) in [
        ("~/scratch/keep/inner", "is"),
        ("~/scratch/keep", "holds"),
        ("~/scratch/keep/inner/deeper", "lies inside"),
    ] {
        let refused = checked_with(|_| rows(takes), Facts::new).expect_err(how);
        assert_eq!(refused.len(), 1, "{how}: {refused:?}");
        assert!(
            refused[0].contains("`pair`")
                && refused[0].contains("`takes`")
                && refused[0].contains("`holds`")
                && refused[0].contains(how),
            "{how}: {refused:?}"
        );
    }
    // The control: a removal beside the kept path, not under or over it, passes for both seats.
    assert!(checked_with(|_| rows("~/scratch/keep2"), Facts::new).is_ok());
}

#[test]
fn a_removal_one_class_gives_and_another_keeps_is_no_removal_and_is_not_refused_against_itself() {
    // Mutation: refusing the removal as one that takes away a path its own keep names, or composing
    // it among the removals the seat runs, fails the asserts.
    let rows = [
        removal("r", &["~/scratch/a"], "5"),
        class("gives", "removes = [\"r\"]"),
        class("keeps", "keeps = [\"r\"]"),
        seat("s", &["gives", "keeps"]),
    ]
    .concat();
    let seats = checked_with(|_| rows.clone(), Facts::new).unwrap();
    let removals = seats[0].removals();
    assert!(removals.allowed.is_empty(), "{removals:?}");
    assert_eq!(removals.denied["r"], ["keeps"]);
}

#[test]
fn a_seat_s_removals_are_the_union_of_its_classes_less_the_kept_for_every_order() {
    // Mutation: letting a class's own gift win over another's keep makes `b` run in some order.
    let rows = |order: &[&str]| {
        [
            removal("a", &["~/scratch/a"], "5"),
            removal("b", &["~/scratch/b"], "5"),
            removal("c", &["~/scratch/c"], "5"),
            class("one", "removes = [\"a\", \"b\"]"),
            class("two", "removes = [\"b\", \"c\"]\nkeeps = [\"a\"]"),
            class("three", "keeps = [\"c\"]"),
            seat("s", order),
        ]
        .concat()
    };
    let mut seen = Vec::new();
    for order in [["one", "two", "three"], ["three", "two", "one"], ["two", "one", "three"]] {
        let seats = checked_with(|_| rows(&order), Facts::new).unwrap();
        let s = seats
            .iter()
            .find(|s| s.of() == &SeatOf::Seat("s".to_string()))
            .unwrap();
        let removals = s.removals();
        assert_eq!(
            removals.allowed.keys().collect::<Vec<_>>(),
            ["b"],
            "{order:?}"
        );
        assert_eq!(removals.allowed["b"], ["one", "two"], "{order:?}");
        assert_eq!(
            removals.denied.keys().collect::<Vec<_>>(),
            ["a", "c"],
            "{order:?}"
        );
        seen.push(format!("{removals:?}"));
    }
    assert!(seen.iter().all(|s| *s == seen[0]), "{seen:?}");
}

#[test]
fn a_home_relative_path_is_read_with_the_home_the_check_is_given() {
    // The check in a commit hook and the check at a start read a path under the home each runs with.
    // Mutation: reading the home from the process, and not from the facts, passes both or neither.
    let rows = [
        removal("r", &["/home/other/scratch/a"], "5"),
        class("c", "removes = [\"r\"]"),
        seat("s", &["c"]),
    ]
    .concat();
    let at = |home: &str| {
        checked_with(
            |_| rows.clone(),
            |p| {
                Facts {
                    home: Some(PathBuf::from(home)),
                    ..Facts::new(p)
                }
            },
        )
    };
    assert!(at("/home/other").is_ok());
    let refused = at("/home/glade").expect_err("under no root of that home");
    assert!(refused[0].contains("under no directory"), "{refused:?}");
}

#[test]
fn a_removal_with_no_paths_is_refused_by_the_load() {
    // Mutation: reading an absent or empty `paths` as a removal of nothing lets the row load.
    let text = "[[removal]]\nid = \"r\"\ndescription = \"d\"\npaths = []\nlimit = 5\n";
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "registry/rows.toml", text);
    let refused = seats::load(&Content::new(d.path(), Vec::new())).unwrap_err();
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(refused[0].line().contains("`r`") && refused[0].line().contains("`paths`"));
}

#[test]
fn a_root_that_is_no_directory_as_written_is_refused_by_the_key() {
    // Mutation: reading a root as the check reads nothing leaves `relative/dir` to pass as a root.
    let refused = checked_with(
        |_| {
            [
                removal("r", &["~/scratch/a"], "5"),
                class("c", "removes = [\"r\"]"),
                seat("s", &["c"]),
            ]
            .concat()
        },
        |p| {
            Facts {
                roots: Some(vec!["relative/dir".to_string(), "~/scratch".to_string()]),
                ..Facts::new(p)
            }
        },
    )
    .expect_err("refused");
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(
        refused[0].contains("`[start] removal_roots`") && refused[0].contains("`relative/dir`")
    );
}

#[test]
fn a_home_relative_path_with_no_home_known_is_refused() {
    // Mutation: reading an unknown home as the root directory lets `~/scratch/a` pass as `/scratch/a`.
    let refused = checked_with(
        |_| {
            [
                removal("r", &["~/scratch/a"], "5"),
                class("c", "removes = [\"r\"]"),
                seat("s", &["c"]),
            ]
            .concat()
        },
        |p| {
            Facts {
                home: None,
                ..Facts::new(p)
            }
        },
    )
    .expect_err("refused");
    assert!(refused.iter().any(|l| l.contains("home")), "{refused:?}");
}
