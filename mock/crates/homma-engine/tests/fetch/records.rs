//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a store is taken to hold: its own records and none below it, git asked for the ones that are not
//! here and believed only where it answers, and an address near one that is held.

use super::*;

/// A page `old` for `url` that git alone holds.
fn away(root: &Path, url: &str) {
    hold(root, "old", url, 86_400);
    git_in(root, &["add", "pages"]);
    std::fs::remove_file(root.join("pages/old.toml")).unwrap();
    std::fs::remove_file(root.join("pages/old.html")).unwrap();
}

/// The table of `workspace` with `store` for its store and the program `command`.
fn table(root: &Path, store: &str, command: &str) {
    put(
        root,
        "homma.toml",
        &format!(
            "{}\n[fetch]\nstores = [\"{store}\"]\ncommand = [\"{command}\", \"--store\"]\n",
            minimal_config_toml()
        ),
    );
}

// Mutation that fails each case: a failure of git's list taken for an empty one, so that the page git alone
// holds is asked of the web.
#[test]
fn a_repository_git_cannot_list_makes_no_request_and_names_the_way_on() {
    let index = |root: &Path| put(root, ".git/index", "no index\n");
    let gone = |root: &Path| {
        std::fs::remove_dir_all(root.join(".git")).unwrap();
        put(root, ".git", "gitdir: gone\n");
    };
    let config = |root: &Path| put(root, ".git/config", "[core\n");
    type Lay<'l> = &'l dyn Fn(&Path);
    let cases: [(&str, Lay<'_>); 3] = [("index", &index), ("gone", &gone), ("config", &config)];
    for (named, lay) in cases {
        let d = workspace(&files(9));
        away(d.path(), URL);
        // THE CONTROL: with git as it was the page is held.
        assert_eq!(document(d.path(), &[URL])["from"], "workspace", "{named}");
        lay(d.path());
        let (exit, out, said) = fetch(d.path(), &[URL]);
        assert_eq!((exit, out.as_str()), (Some(1), ""), "{named}: {said}");
        assert!(
            said.contains("not read: pages: ") && said.contains("`--again`"),
            "{named}: {said}"
        );
        assert_eq!(started(d.path()), Vec::<String>::new(), "{named}");
        assert_eq!(fetch(d.path(), &["--again", URL]).0, Some(0), "{named}");
        assert_eq!(started(d.path()).len(), 1, "{named}");
    }
}

// Mutation that fails it: a root in no repository taken for one git failed in.
#[test]
fn a_root_in_no_repository_has_the_disk_alone_and_asks_the_web_for_the_rest() {
    let d = workspace(&files(9));
    std::fs::remove_dir_all(d.path().join(".git")).unwrap();
    hold(d.path(), "oar", "https://pier.invalid/oar", 86_400);
    let (exit, out, said) = fetch(d.path(), &["https://pier.invalid/oar"]);
    assert_eq!((exit, said.as_str()), (Some(0), ""));
    assert!(out.starts_with("pages/oar.html\n"), "{out}");
    assert_eq!(started(d.path()), Vec::<String>::new());
    let (exit, _, said) = fetch(d.path(), &[URL]);
    assert_eq!(
        (exit, said.contains("not read")),
        (Some(0), false),
        "{said}"
    );
    assert_eq!(started(d.path()).len(), 1);
}

// Mutation that fails it: git's list taken with what is below the store, which gives a page of the store
// itself under the title of the record below.
#[test]
fn a_record_below_a_store_is_none_of_its_own_here_or_in_git() {
    for here in [true, false] {
        let d = workspace("exit 0");
        let root = d.path();
        hold(root, "a", "https://pier.invalid/oar", 86_400);
        put(
            root,
            "pages/sub/lamp.toml",
            &format!("url = \"{URL}\"\nfile = \"a.html\"\ntitle = \"The lamp\"\n"),
        );
        git_in(root, &["add", "pages"]);
        if !here {
            std::fs::remove_dir_all(root.join("pages/sub")).unwrap();
        }
        let (exit, out, said) = fetch(root, &[URL]);
        assert_eq!((exit, out.as_str()), (Some(1), ""), "{here}: {said}");
        assert_eq!(started(root).len(), 1, "{here}");
        // THE CONTROL: the store's own page is held.
        let got = document(root, &["https://pier.invalid/oar"]);
        assert_eq!(got["pages"][0]["path"], "pages/a.html", "{here}");
    }
}

// Mutation that fails it: the store compared with git's paths as it is written.
#[test]
fn a_store_written_in_another_way_holds_what_git_alone_has() {
    for store in ["pages", "./pages", "pages/", "more/../pages", "pages/."] {
        let d = workspace(&files(9));
        away(d.path(), URL);
        table(d.path(), store, "tools/get");
        let got = document(d.path(), &[URL]);
        assert_eq!(
            (&got["from"], &got["pages"][0]["path"]),
            (
                &serde_json::json!("workspace"),
                &serde_json::json!("pages/old.html")
            ),
            "{store}"
        );
        assert_eq!(started(d.path()), Vec::<String>::new(), "{store}");
    }
    // The workspace root itself, whose list git gives with every directory below it.
    let d = workspace(&files(9));
    table(d.path(), ".", "tools/get");
    put(d.path(), "a.html", "");
    put(
        d.path(),
        "a.toml",
        &format!("url = \"{URL}\"\nfile = \"a.html\"\n"),
    );
    git_in(d.path(), &["add", "a.toml", "a.html"]);
    std::fs::remove_file(d.path().join("a.toml")).unwrap();
    assert_eq!(document(d.path(), &[URL])["pages"][0]["path"], "a.html");
}

// Mutation that fails it: a link to nothing read as a store that is not there.
#[test]
fn a_store_that_is_a_link_to_nothing_is_not_known_to_hold_nothing() {
    let d = workspace(&files(9));
    table(d.path(), "held", "tools/get");
    std::os::unix::fs::symlink("nowhere", d.path().join("held")).unwrap();
    let (exit, _, said) = fetch(d.path(), &[URL]);
    assert_eq!(exit, Some(1), "{said}");
    assert!(said.contains("not read: held: "), "{said}");
    assert_eq!(started(d.path()), Vec::<String>::new());
    // THE CONTROL: a store that is not there holds nothing, and the web is asked.
    std::fs::remove_file(d.path().join("held")).unwrap();
    fetch(d.path(), &[URL]);
    assert_eq!(started(d.path()).len(), 1);
}

// Mutation that fails each case: an ending taken off a host or a query, or not off a path a query follows.
#[test]
fn an_ending_is_the_path_s_alone_and_never_the_host_s_or_the_query_s() {
    for (held, asked, near) in [
        ("https://point.md", "https://point/", false),
        ("https://point.html", "https://point", false),
        (
            "https://pier.invalid/get?f=a.md",
            "https://pier.invalid/get?f=a.html",
            false,
        ),
        (
            "https://pier.invalid/r?u=x/",
            "https://pier.invalid/r?u=x",
            false,
        ),
        (
            "https://pier.invalid/lamp?of=dusk",
            "https://pier.invalid/lamp?of=dawn",
            false,
        ),
        (
            "https://pier.invalid/lamp?of=dusk",
            "https://pier.invalid/lamp",
            false,
        ),
        ("https://point.md", "https://point.md/", true),
        (
            "https://pier.invalid/lamp.md?of=dusk",
            "http://pier.invalid/lamp?of=dusk",
            true,
        ),
        (
            "https://pier.invalid/lamp/?of=dusk",
            "https://pier.invalid/lamp.html?of=dusk",
            true,
        ),
        (
            "https://www.pier.invalid/r?u=https://x/",
            "https://pier.invalid/r?u=https://x/",
            true,
        ),
    ] {
        for in_git in [false, true] {
            let d = workspace("exit 0");
            if in_git {
                away(d.path(), held);
            } else {
                hold(d.path(), "old", held, 86_400);
            }
            let (_, out, said) = fetch(d.path(), &[asked]);
            let said = format!("{held} {asked} {in_git}: {out}{said}");
            assert_eq!(out.starts_with("not held, and held under"), near, "{said}");
            assert_eq!(started(d.path()).is_empty(), near, "{said}");
            // Whatever it is near to, a page is found by its own address.
            assert_eq!(document(d.path(), &[held])["from"], "workspace", "{said}");
        }
    }
}

// Mutation that fails it: the text of a record that does not read asked for the address as it is given alone.
#[test]
fn a_broken_record_of_a_near_address_makes_no_request() {
    for (held, stops) in [
        ("http://pier.invalid/lamp/?of=dusk", true),
        ("https://pier.invalid/lamp?of=dawn", false),
    ] {
        let d = workspace("exit 0");
        put(
            d.path(),
            "pages/broken.toml",
            &format!("title = \"A \\ B\"\nurl = \"{held}\"\nfile = \"a.html\"\n"),
        );
        let (exit, _, said) = fetch(d.path(), &[URL]);
        assert_eq!(exit, Some(1), "{held}: {said}");
        assert!(
            said.contains("not read: pages/broken.toml: "),
            "{held}: {said}"
        );
        assert_eq!(started(d.path()).is_empty(), stops, "{held}: {said}");
    }
}

// Mutation that fails it: the page a program filed under a near address not named, or named where none is.
#[test]
fn a_page_filed_under_a_near_address_is_named_in_the_refusal() {
    let near = "http://pier.invalid/lamp/?of=dusk";
    let files = format!(
        "echo new > pages/new.html\nprintf 'file = \"new.html\"\\nurl = \"{near}\"\\n' > pages/new.toml"
    );
    let d = workspace(&files);
    let (exit, out, said) = fetch(d.path(), &[URL]);
    assert_eq!((exit, out.as_str()), (Some(1), ""), "{said}");
    assert!(
        said.contains("no record of") && said.contains(&format!("pages/new.html of {near}")),
        "{said}"
    );
    // THE CONTROL: one filed under an address that is not near is not named.
    let d = workspace(&files.replace(near, "https://pier.invalid/oar"));
    let (_, _, said) = fetch(d.path(), &[URL]);
    assert!(
        said.contains("no record of") && !said.contains("pages/new.html"),
        "{said}"
    );
}

// Mutation that fails it: the blanks of a path folded, which names a file that is not there, or an escape
// in it printed as it is.
#[test]
fn a_path_is_the_one_the_file_has_and_moves_no_terminal() {
    for (name, shown) in [("a  b", "a  b"), ("a\u{1b}[2Jb", "a\\u{1b}[2Jb")] {
        let d = workspace("exit 0");
        put(d.path(), &format!("pages/{name}.html"), "");
        let file = name.replace('\u{1b}', "\\u001b");
        put(
            d.path(),
            "pages/a.toml",
            &format!("url = \"{URL}\"\nfile = \"{file}.html\"\n"),
        );
        let got = document(d.path(), &[URL]);
        assert_eq!(got["pages"][0]["path"], format!("pages/{name}.html"));
        let (_, out, _) = fetch(d.path(), &[URL]);
        assert!(out.starts_with(&format!("pages/{shown}.html\n")), "{out:?}");
    }
}

// Mutation that fails each case: a path, an address or a program's name in a line of the verb printed as it
// is.
#[test]
fn a_line_of_the_verb_moves_no_terminal() {
    let escaped = "https://pier.invalid/\u{1b}[2Jlamp";
    let broken = |root: &Path| put(root, "pages/a\u{1b}[2J.toml", "url = \n");
    let same = |_: &Path| {};
    let no_program = |root: &Path| table(root, "pages", "tools/\\u001b[2J");
    let no_command = |root: &Path| {
        let bare = minimal_config_toml();
        put(
            root,
            "homma.toml",
            &format!("{bare}\n[fetch]\nstores = [\"pages\"]\n"),
        );
    };
    type Lay<'l> = &'l dyn Fn(&Path);
    let cases: [(&str, &str, Lay<'_>, &str); 6] = [
        ("exit 0", URL, &broken, "not read: pages/a\\u{1b}[2J.toml: "),
        (
            "exit 0",
            escaped,
            &same,
            "no record of https://pier.invalid/\\u{1b}[2Jlamp",
        ),
        (
            "exit 7",
            escaped,
            &same,
            "did not fetch https://pier.invalid/\\u{1b}[2Jlamp",
        ),
        (
            "exit 0",
            escaped,
            &no_command,
            "no page of https://pier.invalid/\\u{1b}[2Jlamp",
        ),
        (
            "exit 0",
            "a\u{1b}[2J\nb",
            &same,
            "`a\\u{1b}[2J\\u{a}b` is no address",
        ),
        (
            "exit 0",
            URL,
            &no_program,
            "tools/\\u{1b}[2J` did not start",
        ),
    ];
    for (body, asked, lay, line) in cases {
        let d = workspace(body);
        lay(d.path());
        let (_, _, said) = fetch(d.path(), &[asked]);
        assert!(said.contains(line), "{line}: {said:?}");
        assert!(!said.contains('\u{1b}'), "{line}: {said:?}");
    }
}

// Mutation that fails it: the query left off the words, which gives what cites the page of another query; or
// the ending of the path taken off before it, which no index holds as a phrase.
#[cfg(feature = "search")]
#[test]
fn an_address_with_a_query_is_found_where_it_is_cited_as_it_is() {
    let d = citing(&files(9), "[\"notes\"]", NOTES);
    let notes = d.path().join("notes");
    let asked = "https://pier.invalid/lamp.md?of=dusk";
    let other = "Read at <https://pier.invalid/lamp.md?of=dawn> in the morning.\n";
    put(d.path(), "notes/oars.md", other);
    put(
        d.path(),
        "notes/lamps.md",
        &format!("Read at <{asked}> in the dusk.\n"),
    );
    std::fs::remove_file(notes.join(".muisti/index.sqlite")).unwrap();
    support::corpus::index(&notes, &muisti::Corpus::new(&notes));
    hold(d.path(), "old", asked, 86_400);
    let got = document(d.path(), &[asked]);
    assert_eq!(citing_paths(&got, 0), ["lamps.md"], "{got}");
}
