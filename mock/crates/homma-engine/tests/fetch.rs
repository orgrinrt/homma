//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma fetch` through the binary: a page the workspace holds is answered with nothing asked of the
//! web, and one it does not hold is fetched by the workspace's program, once. The program is the only
//! way to the web the verb has, and the one here writes a line down each time it is started.
#![cfg(unix)]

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
                {"path": "pages/late.html", "title": "The lamp", "fetched": "1970-01-11",
                 "content_type": "text/html", "here": true},
                {"path": "pages/old.html", "title": "The lamp", "fetched": "1970-01-02",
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

// Mutation that fails it: the flag passed over, or an old page taken for the one it fetched.
#[test]
fn a_fetch_said_outright_is_made_whatever_is_held_and_has_to_file_a_page() {
    let d = workspace(&files(864_000));
    hold(d.path(), "old", URL, 86_400);
    let got = document(d.path(), &["--again", URL]);
    assert_eq!(got["from"], "web");
    assert_eq!(got["pages"].as_array().unwrap().len(), 2);
    assert_eq!(got["pages"][0]["path"], "pages/new864000.html");
    assert_eq!(started(d.path()).len(), 1);
    let idle = workspace("exit 0");
    hold(idle.path(), "old", URL, 86_400);
    let (exit, out, said) = fetch(idle.path(), &["--again", URL]);
    assert_eq!((exit, out.as_str()), (Some(1), ""));
    assert!(said.contains("filed no record"), "{said}");
}

// Mutation that fails it: a program that failed or filed nothing answered as though the page were there.
#[test]
fn a_program_that_fails_or_files_nothing_is_said_in_a_line_and_by_the_exit() {
    for (body, code, word) in [
        ("exit 7", 7, "did not fetch"),
        ("kill -TERM $$", 1, "did not fetch"),
        ("exit 0", 1, "filed no record"),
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

// Mutation that fails it: one record that does not read ending the question, or passed over in silence;
// or a file that is not checked out said to be there.
#[test]
fn a_record_that_does_not_read_is_named_and_a_file_that_is_not_here_is_said_not_to_be() {
    let d = workspace("exit 0");
    hold(d.path(), "old", URL, 86_400);
    put(d.path(), "pages/broken.toml", "url = \"x\"\nfile = \n");
    put(
        d.path(),
        "pages/undated.toml",
        "url = \"x\"\nfile = \"y\"\n",
    );
    std::fs::remove_file(d.path().join("pages/old.html")).unwrap();
    let (exit, out, said) = fetch(d.path(), &[URL]);
    assert_eq!(exit, Some(0), "{said}");
    assert!(
        out.contains("pages/old.html, not checked out here"),
        "{out}"
    );
    for name in ["pages/broken.toml", "pages/undated.toml"] {
        assert!(said.contains(name), "{said}");
    }
    assert!(!said.contains("corpus.toml"), "{said}");
    assert_eq!(said.lines().count(), 2, "{said}");
}
