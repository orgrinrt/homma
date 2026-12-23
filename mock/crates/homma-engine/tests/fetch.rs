//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma fetch` through the binary: a page the workspace holds is answered with nothing asked of the
//! web, and one it does not hold is fetched by the workspace's program, once. The program is the only
//! way to the web the verb has, and the one here writes a line down each time it is started.
#![cfg(unix)]

#[path = "fetch/records.rs"]
mod records;
mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use support::{bin, git, minimal_config_toml};

const URL: &str = "https://pier.invalid/lamp?of=dusk";

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A page `name` of the store, its record as a program of the workspace's own would write it.
fn hold(root: &Path, name: &str, url: &str, at: i64) {
    put(root, &format!("pages/{name}.html"), "<p>a lamp</p>\n");
    put(
        root,
        &format!("pages/{name}.toml"),
        &format!(
            "# written by hand\nhash = \"{name}\"\nfile = \"{name}.html\"\nurl = \"{url}\"\n\
             fetched_at = {at}\ncontent_type = \"text/html\"\ntitle = \"The lamp\"\nnote = \"kept\"\n"
        ),
    );
}

/// A workspace whose program for a fetch is `body` after it has written its arguments to `started`.
fn workspace(body: &str) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    assert!(
        git()
            .args(["init", "-q"])
            .current_dir(root)
            .status()
            .unwrap()
            .success()
    );
    put(
        root,
        "homma.toml",
        &format!(
            "{}\n[fetch]\nstores = [\"pages\"]\ncommand = [\"tools/get\", \"--store\"]\n",
            minimal_config_toml()
        ),
    );
    put(root, "pages/corpus.toml", "a = 1\n");
    put(
        root,
        "tools/get",
        &format!("#!/bin/sh\necho \"$*\" >> started\n{body}\n"),
    );
    let program = std::fs::Permissions::from_mode(0o755);
    std::fs::set_permissions(root.join("tools/get"), program).unwrap();
    d
}

/// A program that files a page of the address it is given, fetched at `at`.
fn files(at: i64) -> String {
    format!(
        "echo 'a word of its own'\necho new > pages/new{at}.html\nprintf 'file = \"new{at}.html\"\\nurl \
         = \"%s\"\\nfetched_at = {at}\\n' \"$2\" > pages/new{at}.toml"
    )
}

/// `homma fetch <args>` in `root`: its exit, its standard output and its standard error.
fn fetch(root: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = bin()
        .arg("fetch")
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

fn document(root: &Path, args: &[&str]) -> serde_json::Value {
    let (exit, out, said) = fetch(root, &[&["--output", "json"], args].concat());
    assert_eq!(exit, Some(0), "{said}");
    serde_json::from_str(&out).unwrap()
}

/// What the program was given each time it was started.
fn started(root: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(root.join("started")).unwrap_or_default();
    text.lines().map(str::to_string).collect()
}

// Mutation that fails it: the program started before the records are asked, a record passed over for a
// line or a key its own writer put in it, or the fragment taken for another page.
#[test]
fn a_page_the_workspace_holds_makes_no_request() {
    let d = workspace(&files(9));
    hold(d.path(), "old", URL, 86_400);
    hold(d.path(), "late", URL, 864_000);
    hold(d.path(), "other", "https://pier.invalid/oar", 86_400);
    for url in [URL.to_string(), format!("{URL}#wick")] {
        let got = document(d.path(), &[&url]);
        assert_eq!(got["from"], "workspace");
        assert_eq!(
            got["pages"],
            serde_json::json!([
                {"url": URL, "path": "pages/late.html", "title": "The lamp", "fetched": "1970-01-11",
                 "content_type": "text/html", "here": true},
                {"url": URL, "path": "pages/old.html", "title": "The lamp", "fetched": "1970-01-02",
                 "content_type": "text/html", "here": true},
            ])
        );
    }
    let (exit, out, said) = fetch(d.path(), &[URL]);
    assert_eq!((exit, said.as_str()), (Some(0), ""));
    assert!(
        out.starts_with("pages/late.html\n    The lamp, 1970-01-11, text/html\n"),
        "{out}"
    );
    assert!(out.contains("a new fetch from the web"), "{out}");
    assert!(
        out.contains("homma fetch --again") && out.contains(URL),
        "{out}"
    );
    assert_eq!(started(d.path()), Vec::<String>::new());
}

// Mutation that fails it: the program not started, started twice, or its words on standard output.
#[test]
fn a_page_it_does_not_hold_is_fetched_once_and_filed_and_then_held() {
    let d = workspace(&files(172_800));
    let (exit, out, said) = fetch(d.path(), &[URL, "--", "--title", "The lamp"]);
    assert_eq!(exit, Some(0), "{said}");
    assert!(
        out.starts_with("pages/new172800.html\n") && !out.contains("a word"),
        "{out}"
    );
    assert!(said.contains("a word of its own"), "{said}");
    assert_eq!(started(d.path()), [format!(
        "--store {URL} --title The lamp"
    )]);
    let got = document(d.path(), &[URL]);
    assert_eq!(
        (&got["from"], &got["pages"][0]["fetched"]),
        (
            &serde_json::json!("workspace"),
            &serde_json::json!("1970-01-03")
        )
    );
    assert_eq!(started(d.path()).len(), 1);
}

// Mutation that fails it: the flag passed over, or a fetch that gave what was held taken for a failure.
#[test]
fn a_fetch_said_outright_is_made_whatever_is_held_and_says_where_nothing_changed() {
    let d = workspace(&files(864_000));
    hold(d.path(), "old", URL, 86_400);
    let got = document(d.path(), &["--again", URL]);
    assert_eq!(
        (&got["from"], &got["unchanged"]),
        (&serde_json::json!("web"), &serde_json::json!(false))
    );
    assert_eq!(got["pages"].as_array().unwrap().len(), 2);
    assert_eq!(got["pages"][0]["path"], "pages/new864000.html");
    assert_eq!(started(d.path()).len(), 1);
    // A program that keeps its pages by their bytes files nothing where they are the same.
    let same = workspace("exit 0");
    hold(same.path(), "old", URL, 86_400);
    let got = document(same.path(), &["--again", URL]);
    assert_eq!(
        (&got["from"], &got["unchanged"]),
        (&serde_json::json!("web"), &serde_json::json!(true))
    );
    let (_, out, _) = fetch(same.path(), &["--again", URL]);
    assert!(
        out.starts_with(
            "fetched again, and its records say what they said before:\npages/old.html\n"
        ),
        "{out}"
    );
    assert!(!out.contains("a new fetch"), "{out}");
}

// Mutation that fails it: a program that failed or filed nothing answered as though the page were there.
#[test]
fn a_program_that_fails_or_files_nothing_is_said_in_a_line_and_by_the_exit() {
    for (body, code, word) in [
        ("exit 7", 7, "did not fetch"),
        ("kill -TERM $$", 1, "did not fetch"),
        ("exit 0", 1, "no record of"),
    ] {
        let d = workspace(body);
        let (exit, out, said) = fetch(d.path(), &[URL]);
        assert_eq!((exit, out.as_str()), (Some(code), ""), "{body}: {said}");
        assert!(said.contains(word) && said.contains(URL), "{body}: {said}");
    }
}

// Mutation that fails it: a key that is unset read with a default, or not named.
#[test]
fn a_table_that_names_no_store_or_no_program_is_refused_by_its_key() {
    let d = workspace("exit 0");
    let bare = minimal_config_toml();
    for (table, key) in [
        ("", "`stores`"),
        ("[fetch]\nstores = [\"pages\"]\n", "`command`"),
        (
            "[fetch]\nstores = [\"pages\"]\ncommand = []\n",
            "names no program",
        ),
        (
            "[fetch]\nstores = [\"pages\"]\ncommand = \"tools/none\"\n",
            "did not start",
        ),
    ] {
        put(d.path(), "homma.toml", &format!("{bare}\n{table}"));
        let (exit, out, said) = fetch(d.path(), &[URL]);
        assert_eq!((exit, out.as_str()), (Some(1), ""), "{table}: {said}");
        assert!(said.contains(key), "{table}: {said}");
    }
    // The control: a page that is held needs no program.
    put(
        d.path(),
        "homma.toml",
        &format!("{bare}\n[fetch]\nstores = [\"pages\"]\n"),
    );
    hold(d.path(), "old", URL, 86_400);
    assert_eq!(fetch(d.path(), &[URL]).0, Some(0));
    assert_eq!(started(d.path()), Vec::<String>::new());
}

// Mutation that fails it: a record of another address that does not read ending the question or passed
// over in silence; a key that is not needed holding up the page; or a file that is no record named.
#[test]
fn a_record_of_another_page_that_does_not_read_is_named_and_a_key_not_needed_holds_up_nothing() {
    let d = workspace(&files(9));
    hold(d.path(), "old", URL, 86_400);
    put(d.path(), "pages/broken.toml", "url = \"x\"\nfile = \n");
    put(
        d.path(),
        "pages/loose.toml",
        &format!(
            "url = \"{URL}#wick\"\nfile = \"loose.html\"\nfetched_at = 2026-12-23\ntitle = 5\n"
        ),
    );
    put(d.path(), "pages/loose.html", "<p></p>");
    let (exit, out, said) = fetch(d.path(), &[URL]);
    assert_eq!(exit, Some(0), "{said}");
    assert!(
        out.contains("pages/old.html\n") && out.contains("pages/loose.html\n"),
        "{out}"
    );
    assert_eq!(said.lines().count(), 1, "{said}");
    assert!(said.contains("pages/broken.toml"), "{said}");
    assert_eq!(started(d.path()), Vec::<String>::new());
}

// Mutation that fails each case: the web asked where it is not known whether the page is held.
#[test]
fn what_may_be_of_the_address_and_does_not_read_makes_no_request_and_names_the_way_on() {
    let broken = |root: &Path| {
        put(
            root,
            "pages/sggx.toml",
            &format!("url = \"{URL}\"\ntitle = \"A \\ B\"\nfile = \"a.html\"\n"),
        );
    };
    let outside = |root: &Path| {
        put(
            root,
            "pages/out.toml",
            &format!("url = \"{URL}\"\nfile = \"../homma.toml\"\n"),
        );
    };
    let no_directory = |root: &Path| {
        std::fs::remove_dir_all(root.join("pages")).unwrap();
        put(root, "pages", "a file\n");
    };
    type Lay<'l> = &'l dyn Fn(&Path);
    let cases: [(&str, Lay<'_>); 3] = [
        ("pages/sggx.toml", &broken),
        ("no file beside it", &outside),
        ("pages: ", &no_directory),
    ];
    for (named, lay) in cases {
        let d = workspace("exit 0");
        lay(d.path());
        let (exit, out, said) = fetch(d.path(), &[URL]);
        assert_eq!((exit, out.as_str()), (Some(1), ""), "{named}: {said}");
        assert!(
            said.contains(named) && said.contains("`--again`"),
            "{named}: {said}"
        );
        assert_eq!(started(d.path()), Vec::<String>::new(), "{named}");
        fetch(d.path(), &["--again", URL]);
        assert_eq!(started(d.path()).len(), 1, "{named}");
    }
}

fn git_in(root: &Path, args: &[&str]) {
    let line = [&["-c", "user.name=t", "-c", "user.email=t@example.invalid"], args].concat();
    assert!(
        git()
            .args(line)
            .current_dir(root)
            .status()
            .unwrap()
            .success(),
        "{args:?}"
    );
}

// Mutation that fails it: the records on the disk alone asked, or a page that is nowhere said to be held.
#[test]
fn a_page_in_git_that_is_not_checked_out_is_held_and_one_that_is_nowhere_is_not() {
    let d = workspace(&files(9));
    hold(d.path(), "old", URL, 86_400);
    git_in(d.path(), &["add", "pages"]);
    git_in(d.path(), &["commit", "-q", "-m", "pages"]);
    for name in ["old.toml", "old.html"] {
        let path = format!("pages/{name}");
        git_in(d.path(), &["update-index", "--skip-worktree", &path]);
        std::fs::remove_file(d.path().join(path)).unwrap();
    }
    let got = document(d.path(), &[URL]);
    assert_eq!(
        (&got["from"], &got["pages"][0]["here"]),
        (&serde_json::json!("workspace"), &serde_json::json!(false))
    );
    let (_, out, _) = fetch(d.path(), &[URL]);
    assert!(out.contains("in git and not checked out here"), "{out}");
    assert_eq!(started(d.path()), Vec::<String>::new());
    // A record whose file neither the disk nor git has holds nothing.
    let gone = workspace(&files(9));
    hold(gone.path(), "old", URL, 86_400);
    std::fs::remove_file(gone.path().join("pages/old.html")).unwrap();
    assert_eq!(document(gone.path(), &[URL])["from"], "web");
}

// Mutation that fails it: an address near one that is held asked of the web, or taken for the same.
#[test]
fn an_address_near_one_that_is_held_is_answered_with_it_and_asks_nothing_of_the_web() {
    let d = workspace(&files(9));
    hold(d.path(), "old", "https://www.pier.invalid/lamp.md", 86_400);
    for near in ["http://pier.invalid/lamp", "https://pier.invalid/lamp/"] {
        let (exit, out, _) = fetch(d.path(), &[near]);
        assert_eq!(exit, Some(1), "{near}");
        assert!(
            out.starts_with("not held, and held under an address near it:\n"),
            "{out}"
        );
        assert!(
            out.contains("https://www.pier.invalid/lamp.md") && out.contains("--again"),
            "{out}"
        );
    }
    assert_eq!(started(d.path()), Vec::<String>::new());
    // THE CONTROL: another page of the same site is not near.
    fetch(d.path(), &["https://pier.invalid/oar"]);
    assert_eq!(started(d.path()).len(), 1);
}

// Mutation that fails it: any one of them handed to the program, which takes a dash for a flag.
#[test]
fn what_is_no_address_of_the_web_starts_nothing_and_is_held_by_nothing() {
    let d = workspace(&files(9));
    put(
        d.path(),
        "pages/empty.toml",
        "url = \"\"\nfile = \"empty.html\"\n",
    );
    put(d.path(), "pages/empty.html", "");
    for no in [
        "",
        "#x",
        "https://",
        "--timeout",
        "-x",
        "pier.invalid/lamp",
        "file:///etc/passwd",
    ] {
        let (exit, out, said) = fetch(d.path(), &["--again", "--", no]);
        assert_eq!((exit, out.as_str()), (Some(1), ""), "{no}: {said}");
        assert!(said.contains("no address of the web"), "{no}: {said}");
    }
    assert_eq!(started(d.path()), Vec::<String>::new());
}

// Mutation that fails it: what a record says printed as it is, which lets a page's title write a line of
// the answer.
#[test]
fn a_title_that_breaks_its_line_or_moves_a_terminal_is_printed_on_one() {
    let d = workspace("exit 0");
    put(d.path(), "pages/a.html", "");
    put(
        d.path(),
        "pages/a.toml",
        &format!("url = \"{URL}\"\nfile = \"a.html\"\ntitle = \"A\\nB\\u001b[2J\\tC\"\n"),
    );
    let (_, out, _) = fetch(d.path(), &[URL]);
    assert!(out.starts_with("pages/a.html\n    A B [2J C\n"), "{out:?}");
}

// Mutation that fails it: the program looked for, or started, in the directory the verb is run in; the
// second store not asked; or words that go nowhere not said to.
#[test]
fn the_verb_is_the_workspace_s_from_any_directory_and_every_store_is_asked() {
    let d = workspace(&files(9));
    let table = "[fetch]\nstores = [\"pages\", \"more\"]\ncommand = [\"tools/get\", \"--store\"]\n";
    put(
        d.path(),
        "homma.toml",
        &format!("{}\n{table}", minimal_config_toml()),
    );
    let away = tempfile::tempdir().unwrap();
    let from = |args: &[&str]| {
        let out = bin()
            .arg("--dir")
            .arg(d.path())
            .arg("fetch")
            .args(args)
            .current_dir(away.path())
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    };
    let (exit, out, said) = from(&[URL]);
    assert_eq!(exit, Some(0), "{said}");
    assert!(out.starts_with("pages/new9.html\n"), "{out}");
    let other = "https://pier.invalid/oar";
    put(d.path(), "more/oar.html", "");
    put(
        d.path(),
        "more/oar.toml",
        &format!("url = \"{other}\"\nfile = \"oar.html\"\n"),
    );
    let (exit, out, said) = from(&[other, "a", "word"]);
    assert_eq!(
        (exit, out.lines().next()),
        (Some(0), Some("more/oar.html")),
        "{said}"
    );
    assert!(said.contains("went nowhere"), "{said}");
    assert_eq!(started(d.path()).len(), 1);
}

/// The note that cites pages, a line of it an address less what a near one differs in, and one that goes
/// on from it.
#[cfg(feature = "search")]
const NOTE: &str = "# On lamps\n\nRead at <https://www.pier.invalid/lamp.md> in the dusk.\n";

/// `workspace(body)` with the corpus `notes`, whose `NOTE` cites `https://pier.invalid/lamp`, asked by the
/// preset `notes` as `[fetch] beside` names it, and `more` after its table.
#[cfg(feature = "search")]
fn citing(body: &str, beside: &str, more: &str) -> tempfile::TempDir {
    let d = workspace(body);
    let root = d.path();
    put(root, "notes/muisti.toml", "");
    put(root, "notes/.gitignore", ".muisti/\n");
    put(root, "notes/lamps.md", NOTE);
    put(
        root,
        "notes/oars.md",
        "# On oars\n\nAn invalid pier has no lamp.\n",
    );
    std::fs::create_dir_all(root.join("notes/.muisti")).unwrap();
    git_in(root, &["add", "notes"]);
    let notes = root.join("notes");
    support::corpus::index(&notes, &muisti::Corpus::new(&notes));
    let manifest = std::fs::read_to_string(root.join("homma.toml")).unwrap();
    put(
        root,
        "homma.toml",
        &format!("{manifest}beside = {beside}\n{more}"),
    );
    d
}

/// The table of a preset that keeps what is under no other path than the notes'.
#[cfg(feature = "search")]
const NOTES: &str = "\n[search.presets.notes]\nunder = [\"lamps.md\", \"oars.md\", \"more/\"]\n";

#[cfg(feature = "search")]
const LAMP: &str = "https://pier.invalid/lamp";

/// The path of each hit of the group `at` of `got`.
#[cfg(feature = "search")]
fn citing_paths(got: &serde_json::Value, at: usize) -> Vec<&str> {
    let hits = got["cited"][at]["hits"].as_array().unwrap();
    hits.iter().map(|h| h["path"].as_str().unwrap()).collect()
}

// Mutation that fails it: the address asked as loose words, which the oars hold too, or whole, which the
// note's own spelling of it does not hold; or the groups left out where the page is held.
#[cfg(feature = "search")]
#[test]
fn what_cites_the_address_stands_after_a_page_that_is_held() {
    let d = citing(&files(9), "[\"notes\"]", NOTES);
    hold(d.path(), "old", LAMP, 86_400);
    let got = document(d.path(), &[LAMP]);
    assert_eq!(got["from"], "workspace");
    assert_eq!(got["cited"][0]["preset"], "notes");
    assert_eq!(citing_paths(&got, 0), ["lamps.md"], "{got}");
    let (exit, out, said) = fetch(d.path(), &[LAMP]);
    assert_eq!((exit, said.as_str()), (Some(0), ""));
    let (pages, rest) = out.split_once("CITED, by the preset `notes`\n").unwrap();
    assert!(pages.starts_with("pages/old.html\n"), "{out}");
    assert!(rest.contains("lamps.md:"), "{out}");
    // Beside a page that is only near as well.
    let (exit, out, _) = fetch(d.path(), &["http://pier.invalid/lamp/"]);
    assert_eq!(exit, Some(1));
    assert!(out.contains("CITED, by the preset `notes`\n"), "{out}");
    // THE CONTROL: an address nothing cites has a group with no hit, and none is printed.
    hold(d.path(), "oar", "https://pier.invalid/oar", 86_400);
    let got = document(d.path(), &["https://pier.invalid/oar"]);
    assert_eq!(got["cited"][0]["hits"], serde_json::json!([]), "{got}");
    assert!(
        !fetch(d.path(), &["https://pier.invalid/oar"])
            .1
            .contains("CITED")
    );
    assert_eq!(started(d.path()), Vec::<String>::new());
}

// Mutation that fails it: the limit of `[search]` taken for the one of `[fetch]`.
#[cfg(feature = "search")]
#[test]
fn each_preset_gives_as_many_as_the_table_of_the_fetch_says() {
    let d = citing(&files(9), "[\"notes\"]\nbeside_limit = 1", NOTES);
    let notes = d.path().join("notes");
    let other = "# Of wicks\n\nTrim one as https://pier.invalid/lamp/wick shows with scissors.\n";
    put(d.path(), "notes/more/wicks.md", other);
    git_in(d.path(), &["add", "notes"]);
    std::fs::remove_file(notes.join(".muisti/index.sqlite")).unwrap();
    support::corpus::index(&notes, &muisti::Corpus::new(&notes));
    hold(d.path(), "old", LAMP, 86_400);
    assert_eq!(citing_paths(&document(d.path(), &[LAMP]), 0).len(), 1);
    // THE CONTROL: with room for them there are two, the one that goes on from the address among them.
    let manifest = std::fs::read_to_string(d.path().join("homma.toml")).unwrap();
    put(
        d.path(),
        "homma.toml",
        &manifest.replace("beside_limit = 1", ""),
    );
    let got = document(d.path(), &[LAMP]);
    let mut paths = citing_paths(&got, 0);
    paths.sort_unstable();
    assert_eq!(paths, ["lamps.md", "more/wicks.md"], "{got}");
}

// Mutation that fails it: the presets asked after the program, which here takes the index away.
#[cfg(feature = "search")]
#[test]
fn what_cites_the_address_is_asked_before_the_web_and_stands_after_what_it_gave() {
    let takes = format!("rm -r notes/.muisti\n{}", files(9));
    for line in [&[LAMP][..], &["--again", LAMP]] {
        let d = citing(&takes, "[\"notes\"]", NOTES);
        let got = document(d.path(), line);
        assert_eq!(got["from"], "web");
        assert_eq!(citing_paths(&got, 0), ["lamps.md"], "{got}");
        assert_eq!(started(d.path()).len(), 1);
    }
}

// Mutation that fails it: what cites the address lost with the page, or said after the reason.
#[cfg(feature = "search")]
#[test]
fn what_cites_the_address_is_said_before_the_reason_where_there_is_no_page() {
    for (body, reason) in [("exit 7", "did not fetch"), ("exit 0", "no record of")] {
        let d = citing(body, "[\"notes\"]", NOTES);
        let (_, out, said) = fetch(d.path(), &[LAMP]);
        assert_eq!(out, "", "{body}");
        let (cited, why) = (said.find("CITED, by the preset `notes`"), said.find(reason));
        assert!(cited.is_some() && cited < why, "{body}: {said}");
    }
}

// Mutation that fails each case: the page held back by a preset, an index or a table that is not right.
#[cfg(feature = "search")]
#[test]
fn a_preset_that_cannot_be_asked_is_said_and_refuses_nothing() {
    for (beside, more, why) in [
        (
            "[\"noets\"]",
            NOTES,
            "not asked: no preset is named `noets`",
        ),
        (
            "[\"gone\"]",
            "\n[search.presets.gone]\nin = [\"nowhere\"]\n",
            "not asked: no index is named `nowhere`",
        ),
        (
            "[\"notes\"]",
            "\n[search]\nmembers = 5\n",
            "what cites the address was not asked: reading `[search]`",
        ),
    ] {
        let d = citing(&files(9), beside, more);
        let (exit, out, said) = fetch(d.path(), &[LAMP]);
        assert_eq!(exit, Some(0), "{beside}: {said}");
        assert!(out.starts_with("pages/new9.html\n"), "{beside}: {out}");
        assert!(
            out.contains(why) || said.contains(why),
            "{beside}: {out}{said}"
        );
        assert_eq!(started(d.path()).len(), 1, "{beside}");
    }
    let d = citing(&files(9), "[\"notes\"]", NOTES);
    std::fs::remove_dir_all(d.path().join("notes/.muisti")).unwrap();
    let (exit, out, said) = fetch(d.path(), &[LAMP]);
    assert_eq!(exit, Some(0), "{said}");
    assert!(
        out.contains("CITED, by the preset `notes`\n  not asked: "),
        "{out}"
    );
}

// Mutation that fails it: the text of a hit printed as it is, which lets a page an index holds move the
// terminal of the one who reads.
#[cfg(feature = "search")]
#[test]
fn a_hit_whose_text_moves_a_terminal_is_printed_with_that_spelled_out() {
    let d = citing(&files(9), "[\"notes\"]", NOTES);
    let notes = d.path().join("notes");
    put(
        d.path(),
        "notes/lamps.md",
        "Read \u{1b}[2Jat https://pier.invalid/lamp in the dusk.\n",
    );
    std::fs::remove_file(notes.join(".muisti/index.sqlite")).unwrap();
    support::corpus::index(&notes, &muisti::Corpus::new(&notes));
    hold(d.path(), "old", LAMP, 86_400);
    let (_, out, _) = fetch(d.path(), &[LAMP]);
    assert!(
        out.contains("Read \\u{1b}[2Jat https://pier.invalid/lamp"),
        "{out:?}"
    );
    assert!(!out.contains('\u{1b}'), "{out:?}");
    // THE CONTROL: the document has the text as it is, which its own form writes as an escape.
    let got = document(d.path(), &[LAMP]);
    let text = got["cited"][0]["hits"][0]["excerpt"].as_str().unwrap();
    assert!(text.contains('\u{1b}'), "{got}");
}
