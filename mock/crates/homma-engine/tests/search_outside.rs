//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma search` through the binary where the question is not asked in a workspace: each form of the
//! question over the files of the directory, where a question goes, and that a clone which lacks some
//! of its objects fetches none of them for one.
#![cfg(feature = "search")]

mod support;

use std::path::Path;

use support::{bin, git};

fn put(root: &Path, rel: &str, text: &[u8]) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// What git printed for `args` in `dir`, which passes.
fn git_in(dir: &Path, args: &[&str]) -> String {
    let out = git()
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// A repository with a source file, a note, an ignored file, a hidden one and a binary one, each
/// holding a line on where the lantern is lit.
fn tree() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    git_in(d.path(), &["init", "-q", "-b", "main"]);
    put(d.path(), ".gitignore", b"built/\n");
    put(d.path(), "src/main.rs", b"fn main() {\n    lantern();\n}\n");
    put(
        d.path(),
        "notes.md",
        b"the pier\nwhere the lantern is lit\nan oar\n",
    );
    put(d.path(), "built/out.rs", b"where the lantern is lit\n");
    put(d.path(), ".hidden.rs", b"where the lantern is lit\n");
    put(d.path(), "image.bin", b"\0\0\nwhere the lantern is lit\n");
    // And one whose first byte that is no text's comes long after such a line.
    let mut late = b"where the lantern is lit\n".to_vec();
    late.extend(b"an oar\n".repeat(60_000));
    late.push(0);
    put(d.path(), "late.bin", &late);
    d
}

/// `homma <args>` run in `dir` with its JSON read: its exit, its answer, and its standard error.
fn asked(dir: &Path, args: &[&str]) -> (Option<i32>, serde_json::Value, String) {
    let out = bin()
        .args(["--output", "json"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    (
        out.status.code(),
        serde_json::from_slice(&out.stdout).unwrap_or_default(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// Each hit as `path:line`, or its path where it is a file.
fn places(answer: &serde_json::Value) -> Vec<String> {
    let hits = answer["hits"]
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"));
    hits.iter()
        .map(|h| {
            let path = h["path"].as_str().unwrap();
            h["line"]
                .as_u64()
                .map_or_else(|| path.to_string(), |n| format!("{path}:{n}"))
        })
        .collect()
}

// Mutation that fails it: an ignored, a hidden or a binary file searched, or the lines numbered from 0.
#[test]
fn a_pattern_gives_each_line_it_matches_of_the_files_ripgrep_would_search() {
    let d = tree();
    let (exit, answer, _) = asked(d.path(), &["search", "lantern"]);
    assert_eq!(exit, Some(0));
    assert_eq!(answer["form"], "pattern");
    assert_eq!(places(&answer), ["notes.md:2", "src/main.rs:2"]);
    assert_eq!(answer["hits"][1]["text"], "lantern();");
    let (_, answer, _) = asked(d.path(), &["search", "^fn \\w+\\("]);
    assert_eq!(places(&answer), ["src/main.rs:1"]);
}

// Mutation that fails it: the glob handed to the walk, which brings the ignored and the hidden back.
#[test]
fn a_glob_gives_each_file_it_takes_and_none_that_is_ignored() {
    let d = tree();
    for (glob, takes) in [
        ("*.rs", &["src/main.rs"][..]),
        ("src/*", &["src/main.rs"]),
        ("*.{md,rs}", &["notes.md", "src/main.rs"]),
        ("*.toml", &[]),
        ("./src/*.rs", &["src/main.rs"]),
    ] {
        let (exit, answer, _) = asked(d.path(), &["search", glob]);
        assert_eq!(
            (exit, answer["form"].as_str()),
            (Some(0), Some("glob")),
            "{glob}"
        );
        assert_eq!(places(&answer), takes, "{glob}");
    }
}

// Mutation that fails it: `follow_links(true)` put into the walk.
#[cfg(unix)]
#[test]
fn no_link_is_followed_out_of_the_directory_nor_to_a_file() {
    let (d, away) = (tree(), tempfile::tempdir().unwrap());
    put(away.path(), "far.rs", b"where the lantern is lit\n");
    std::os::unix::fs::symlink(away.path(), d.path().join("away")).unwrap();
    std::os::unix::fs::symlink(away.path().join("far.rs"), d.path().join("one.rs")).unwrap();
    // THE CONTROL: both lead to a file that reads.
    for there in ["away/far.rs", "one.rs"] {
        assert!(std::fs::read(d.path().join(there)).is_ok(), "{there}");
    }
    for (question, takes) in [
        ("lantern", &["notes.md:2", "src/main.rs:2"][..]),
        ("*.rs", &["src/main.rs"]),
        ("lantern is lit", &["notes.md:2"]),
    ] {
        let (exit, answer, _) = asked(d.path(), &["search", question]);
        assert_eq!(exit, Some(0), "{question}");
        assert_eq!(places(&answer), takes, "{question}");
    }
}

// Mutation that fails it: `same_file_system(true)` taken out of the walk. `/dev/shm` is a file system
// of its own mounted under `/dev`, which any user may write to.
#[cfg(target_os = "linux")]
#[test]
fn a_file_system_mounted_below_is_not_gone_into() {
    use std::os::unix::fs::MetadataExt;

    let below = tempfile::Builder::new()
        .prefix("lantern")
        .tempdir_in("/dev/shm")
        .unwrap();
    put(below.path(), "lit.lantern", b"where the lantern is lit\n");
    let device = |path: &Path| std::fs::metadata(path).unwrap().dev();
    assert_ne!(device(Path::new("/dev")), device(below.path()));
    let (exit, answer, _) = asked(Path::new("/dev"), &["search", "*.lantern"]);
    assert_eq!((exit, places(&answer)), (Some(0), Vec::new()));
    // THE CONTROL: asked in that file system, it is found.
    let (_, answer, _) = asked(below.path(), &["search", "*.lantern"]);
    assert_eq!(places(&answer), ["lit.lantern"]);
}

// Mutation that fails it: the hits in the order they are met and not by their score, or the words held
// to their order.
#[test]
fn prose_gives_the_nearest_lines_best_first_in_any_order_of_the_words() {
    let d = tree();
    put(d.path(), "a.md", b"l-a-n-t-e-r-n l-i-t\nnothing of it\n");
    for question in ["lantern lit", "lit lantern", "lantern, lit?"] {
        let (exit, answer, _) = asked(d.path(), &["search", question]);
        assert_eq!((exit, answer["form"].as_str()), (Some(0), Some("prose")));
        assert_eq!(places(&answer), ["notes.md:2", "a.md:1"], "{question}");
    }
}

// Mutation that fails it: the flag passed over, or a wrong form not named in the refusal.
#[test]
fn the_form_is_said_outright_by_the_flag_and_one_that_does_not_read_is_refused_by_name() {
    let d = tree();
    let (_, answer, _) = asked(d.path(), &["search", "--form", "prose", "lantern"]);
    assert_eq!(answer["form"], "prose");
    let (_, answer, _) = asked(d.path(), &["search", "--form", "glob", "notes.md"]);
    assert_eq!(
        (answer["form"].as_str(), places(&answer)),
        (Some("glob"), vec!["notes.md".to_string()])
    );
    let (_, answer, _) = asked(d.path(), &["search", "--form", "pattern", "the lantern"]);
    assert_eq!(
        (answer["form"].as_str(), places(&answer)),
        (Some("pattern"), vec!["notes.md:2".to_string()])
    );
    let (exit, _, said) = asked(d.path(), &["search", "(lantern"]);
    assert_ne!(exit, Some(0));
    assert!(
        said.contains("taken for a pattern") && said.contains("--form"),
        "{said}"
    );
    for glob in ["../*.md", "!*.md"] {
        let (exit, _, said) = asked(d.path(), &["search", glob]);
        assert_ne!(exit, Some(0), "{glob}");
        assert!(said.contains("under the directory"), "{said}");
    }
}

// Mutation that fails it: the limit not held, or a cut said of an answer that is whole.
#[test]
fn a_limit_cuts_a_pattern_and_a_glob_and_the_answer_says_so() {
    let d = tree();
    for question in ["lantern", "*.{md,rs}"] {
        let (_, cut, _) = asked(d.path(), &["search", "--limit", "1", question]);
        assert_eq!(
            (places(&cut).len(), &cut["cut"]),
            (1, &serde_json::json!(1)),
            "{question}"
        );
        let (_, whole, _) = asked(d.path(), &["search", "--limit", "2", question]);
        assert_eq!(
            (places(&whole).len(), whole.get("cut")),
            (2, None),
            "{question}"
        );
    }
}

// Mutation that fails it: either default taken for the other, or a line printed whole however long.
#[test]
fn where_no_limit_is_asked_prose_gives_ten_and_a_pattern_a_hundred_and_a_line_is_shortened() {
    let d = tempfile::tempdir().unwrap();
    put(
        d.path(),
        "many.md",
        "a lantern lit\n".repeat(150).as_bytes(),
    );
    let (_, prose, _) = asked(d.path(), &["search", "lantern lit"]);
    assert_eq!((places(&prose).len(), prose.get("cut")), (10, None));
    let (_, pattern, _) = asked(d.path(), &["search", "lantern"]);
    assert_eq!(
        (places(&pattern).len(), &pattern["cut"]),
        (100, &serde_json::json!(100))
    );
    put(
        d.path(),
        "long.txt",
        format!("oar{}\n", "x".repeat(5000)).as_bytes(),
    );
    let (_, long, _) = asked(d.path(), &["search", "oar"]);
    assert_eq!(
        long["hits"][0]["text"].as_str().unwrap().chars().count(),
        200
    );
}

// Mutation that fails it: the form not said, or what could not be read passed over in silence.
#[cfg(unix)]
#[test]
fn a_person_is_told_the_form_and_what_could_not_be_read() {
    let d = tree();
    put(d.path(), "src/.ignore", b"{unclosed\n");
    let out = bin()
        .args(["search", "lantern"])
        .current_dir(d.path())
        .output()
        .unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    let first = said.lines().next().unwrap();
    assert!(
        first.contains(", as pattern;") && first.contains("--form"),
        "{said}"
    );
    assert!(said.contains("src/main.rs:2: lantern();"), "{said}");
    assert!(
        said.contains("not read: ") && said.contains(".ignore"),
        "{said}"
    );
}

/// A workspace that has no index, at `ws` under a directory of its own.
fn workspace() -> tempfile::TempDir {
    let d = tree();
    put(
        d.path(),
        "ws/homma.toml",
        b"[workspace]\nname = \"w\"\npath = \".\"\n",
    );
    put(d.path(), "ws/deep/kept.md", b"# Kept\n\nlantern\n");
    git_in(&d.path().join("ws"), &["init", "-q", "-b", "main"]);
    d
}

// Mutation that fails it: a manifest that is found taken for the question asked in its workspace, or a
// question under the root sent to the files.
#[test]
fn a_question_goes_to_the_indexes_from_under_the_root_and_to_the_files_from_anywhere_else() {
    let d = workspace();
    let root = d.path().join("ws");
    let dir = root.to_str().unwrap();
    let outside = d.path().join("src");
    let (_, answer, _) = asked(&outside, &["--dir", dir, "search", "lantern"]);
    assert_eq!(places(&answer), ["main.rs:2"]);
    for here in [root.clone(), root.join("deep")] {
        let (_, answer, _) = asked(&here, &["--dir", dir, "search", "lantern"]);
        assert!(
            answer["indexes"].is_array() && answer.get("form").is_none(),
            "{answer}"
        );
    }
    // What only an index answers is asked of the workspace from anywhere, and so is a named manifest.
    let manifest = root.join("homma.toml");
    let (_, answer, _) = asked(&outside, &[
        "--dir", dir, "search", "--since", "2d", "lantern",
    ]);
    assert!(answer["indexes"].is_array(), "{answer}");
    let (_, answer, _) = asked(&outside, &[
        "--config",
        manifest.to_str().unwrap(),
        "search",
        "lantern",
    ]);
    assert!(answer["indexes"].is_array(), "{answer}");
}

// Mutation that fails it: a flag of the indexes passed over where there is none, or a form taken by one.
#[test]
fn a_flag_that_means_nothing_where_the_question_goes_is_refused_by_name() {
    let d = workspace();
    for flags in [&["--preset", "fresh"][..], &["--in", "x"], &["--members"], &["--summarise"]] {
        let line: Vec<&str> = [&["search"], flags, &["lantern"]].concat();
        let (exit, _, said) = asked(&d.path().join("src"), &line);
        assert_ne!(exit, Some(0));
        assert!(
            said.contains(flags[0]) && said.contains("no workspace"),
            "{said}"
        );
    }
    let (exit, _, said) = asked(&d.path().join("ws"), &["search", "--form", "glob", "*.md"]);
    assert_ne!(exit, Some(0));
    assert!(said.contains("--form"), "{said}");
}

// Mutation that fails it: a citation asked of the indexes or the files, or one that names no place
// passed over in silence.
#[test]
fn a_citation_is_answered_with_its_place_in_a_workspace_and_outside_one() {
    let d = workspace();
    let root = d.path().join("ws");
    for question in ["deep::kept::3", "deep/kept.md:3"] {
        let (exit, answer, _) = asked(&root, &["search", question]);
        assert_eq!(exit, Some(0));
        assert_eq!(
            answer["places"],
            serde_json::json!([{"path": "deep/kept.md", "line": 3, "text": "lantern"}]),
            "{question}"
        );
    }
    let (_, answer, _) = asked(&d.path().join("src"), &["search", "main.rs:2"]);
    assert_eq!(answer["places"][0]["text"], "lantern();");
    for here in [root, d.path().join("src")] {
        let (_, answer, _) = asked(&here, &["search", "deep::nowhere"]);
        let why = answer["uncited"]
            .as_str()
            .unwrap_or_else(|| panic!("{answer}"));
        assert!(why.contains("`deep::nowhere`"), "{why}");
    }
}

// Mutation that fails it: a flag dropped beside a citation in silence, or the limit said to have cut where
// it did not.
#[test]
fn a_flag_beside_a_citation_is_heard() {
    let d = workspace();
    let root = d.path().join("ws");
    put(&root, "deep/kept.txt", b"an oar\n");
    // What only an index answers makes the question one of the indexes.
    for flags in [
        &["--members"][..],
        &["--summarise"],
        &["--preset", "fresh"],
        &["--under", "deep/"],
        &["--class", "human"],
        &["--since", "2d"],
        &["--until", "2026-12-01"],
        &["--spoken"],
        &["--phrase"],
        &["--newest"],
        &["--in", "nowhere"],
    ] {
        let line = [&["search"], flags, &["--", "deep::kept"]].concat();
        let (_, answer, said) = asked(&root, &line);
        // No index carries the name, so the question is refused as one asked of the indexes.
        if flags[0] == "--in" {
            assert!(said.contains("no index is named `nowhere`"), "{said}");
            continue;
        }
        assert!(
            answer["indexes"].is_array() && answer.get("places").is_none(),
            "{flags:?}: {answer} {said}"
        );
    }
    let paths = |answer: &serde_json::Value| answer["places"].as_array().unwrap().len();
    let (_, cut, _) = asked(&root, &["search", "--limit", "1", "deep::kept"]);
    assert_eq!((paths(&cut), &cut["cut"]), (1, &serde_json::json!(1)));
    let (_, whole, _) = asked(&root, &["search", "--limit", "2", "deep::kept"]);
    assert_eq!((paths(&whole), whole.get("cut")), (2, None));
    let (_, whole, _) = asked(&root, &["search", "deep::kept"]);
    assert_eq!((paths(&whole), whole.get("cut")), (2, None));
    let out = bin()
        .args(["search", "--limit", "1", "deep::kept"])
        .current_dir(&root)
        .output()
        .unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    assert!(said.contains("cut at the limit, 1: "), "{said}");
}

// Mutation that fails it: a call named in a sentence taken for an expression, or a brace for one it does not
// read as.
#[test]
fn a_question_that_names_a_call_and_a_glob_of_a_brace_alone_find_what_they_ask() {
    let d = tree();
    for (question, form, takes) in [
        ("fn main() lantern", "prose", &[][..]),
        ("where the lantern() is", "prose", &["notes.md:2"]),
        ("{notes,none}.md", "glob", &["notes.md"]),
    ] {
        let (exit, answer, _) = asked(d.path(), &["search", question]);
        assert_eq!(
            (exit, answer["form"].as_str()),
            (Some(0), Some(form)),
            "{question}"
        );
        assert_eq!(places(&answer), takes, "{question}");
    }
}

/// A clone with no blob but the ones it checked out, of a repository whose file changed since its first
/// commit, and the blob of the first.
fn filtered() -> (tempfile::TempDir, String) {
    let d = tempfile::tempdir().unwrap();
    let up = d.path().join("up");
    put(&up, "notes.md", b"the first lantern\n");
    git_in(&up, &["init", "-q", "-b", "main"]);
    git_in(&up, &["config", "uploadpack.allowFilter", "true"]);
    git_in(&up, &["config", "uploadpack.allowAnySHA1InWant", "true"]);
    git_in(&up, &["add", "notes.md"]);
    git_in(&up, &["commit", "-q", "-m", "one"]);
    put(&up, "notes.md", b"the lantern is lit\n");
    git_in(&up, &["commit", "-qam", "two"]);
    let old = git_in(&up, &["rev-parse", "HEAD~1:notes.md"])
        .trim()
        .to_string();
    let url = format!("file://{}", up.display());
    git_in(d.path(), &[
        "clone",
        "-q",
        "--filter=blob:none",
        &url,
        "clone",
    ]);
    (d, old)
}

/// The objects the clone at `dir` lacks.
fn missing(dir: &Path) -> Vec<String> {
    git_in(dir, &["rev-list", "--objects", "--all", "--missing=print"])
        .lines()
        .filter_map(|line| line.strip_prefix('?').map(str::to_string))
        .collect()
}

/// That `question`, of the form `form`, finds the file of a filtered clone and leaves what it lacks as
/// it was.
fn fetches_none(form: &str, question: &str) {
    let (d, old) = filtered();
    let clone = d.path().join("clone");
    assert_eq!(missing(&clone), std::slice::from_ref(&old));
    let (exit, answer, said) = asked(&clone, &["search", question]);
    assert_eq!(
        (exit, answer["form"].as_str()),
        (Some(0), Some(form)),
        "{said}"
    );
    assert_eq!(places(&answer).len(), 1, "{answer}");
    assert_eq!(missing(&clone), std::slice::from_ref(&old));
    // THE CONTROL: git reading the object it lacks does fetch it, so the count above can move.
    git_in(&clone, &["cat-file", "-p", &old]);
    assert!(missing(&clone).is_empty());
}

// Mutation that fails each of the three: the search run through git over the clone's history.
#[test]
fn a_pattern_over_a_filtered_clone_fetches_nothing() {
    fetches_none("pattern", "lantern");
}

#[test]
fn a_glob_over_a_filtered_clone_fetches_nothing() {
    fetches_none("glob", "*.md");
}

#[test]
fn prose_over_a_filtered_clone_fetches_nothing() {
    fetches_none("prose", "lantern lit");
}

// Mutation that fails each case: the path, or the text of a line or of a place, printed as it is.
#[cfg(unix)]
#[test]
fn a_file_whose_name_or_line_moves_a_terminal_is_printed_with_that_spelled_out() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "a\u{1b}[2J.md", b"the \x1b[31mlantern\n");
    let shown = "a\\u{1b}[2J.md";
    for (question, said) in [
        ("lantern", format!("{shown}:1: the \\u{{1b}}[31mlantern")),
        ("*.md", shown.to_string()),
        (
            "a\u{1b}[2J.md:1",
            format!("{shown}:1\n    the \\u{{1b}}[31mlantern"),
        ),
    ] {
        let out = bin()
            .args(["search", question])
            .current_dir(d.path())
            .output()
            .unwrap();
        let out = String::from_utf8(out.stdout).unwrap();
        assert!(out.contains(&said), "{question:?}: {out:?}");
        assert!(!out.contains('\u{1b}'), "{question:?}: {out:?}");
    }
}
