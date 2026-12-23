//! A question that is a citation: each spelling, what a step names, and what is no citation.

use std::num::NonZeroU64;
use std::path::Path;

use homma_api::SearchConfig;

use super::cite::{Bases, Cited, Read, folded, read};

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

const NOTE: &str = "# The pier\n\nIt is long.\n\n## What a lamp's *for*\n\nLight.\n";

/// A workspace with a note, a rule, a name two files carry, and a corpus of rules.
fn workspace() -> (tempfile::TempDir, Bases) {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "docs/pier.md", NOTE);
    put(
        d.path(),
        ".shared/rules/Search-First.md.tmpl",
        "---\npaths: all\n---\n\n# Search first\n",
    );
    put(d.path(), "docs/twice.md", "one\n");
    put(d.path(), "docs/twice.txt", "two\n");
    put(d.path(), ".git/docs.md", "git's\n");
    let bases = Bases {
        here:      d.path().join("docs"),
        root:      Some(d.path().to_path_buf()),
        corpora:   vec![("rules".to_string(), d.path().join(".shared/rules"))],
        max_bytes: SearchConfig::default().cite_max_bytes,
    };
    (d, bases)
}

fn place(path: &str, line: usize, text: &str) -> Read {
    Read::Places(vec![Cited {
        path: path.to_string(),
        line,
        text: text.to_string(),
    }])
}

// Mutation that fails it: a step matched by the name as it lies and not folded, the last step taken for
// a file alone, or a line taken from the file's start.
#[test]
fn a_reference_path_names_a_file_a_heading_of_it_or_a_line() {
    let (_d, bases) = workspace();
    assert_eq!(
        read("docs::pier", &bases),
        place("docs/pier.md", 1, "# The pier")
    );
    assert_eq!(
        read("docs::pier::what_a_lamp_s_for", &bases),
        place("docs/pier.md", 5, "## What a lamp's *for*")
    );
    assert_eq!(
        read("docs::pier::3", &bases),
        place("docs/pier.md", 3, "It is long.")
    );
    let whole = place(".shared/rules/Search-First.md.tmpl", 5, "# Search first");
    assert_eq!(read("shared::rules::search_first", &bases), whole);
    // By the corpus's name alone.
    assert_eq!(read("rules::search_first", &bases), whole);
}

// Mutation that fails it: the heading or the line not read, or the path looked for in one of the two
// directories alone.
#[test]
fn a_path_names_a_line_or_a_heading_from_where_it_is_asked_and_from_the_root() {
    let (_d, bases) = workspace();
    let heading = place("docs/pier.md", 5, "## What a lamp's *for*");
    assert_eq!(
        read("docs/pier.md:3", &bases),
        place("docs/pier.md", 3, "It is long.")
    );
    assert_eq!(
        read("pier.md:3", &bases),
        place("docs/pier.md", 3, "It is long.")
    );
    assert_eq!(read("docs/pier.md#what-a-lamp-s-for", &bases), heading);
    assert_eq!(
        read(
            "pier.md#What a lamp's for".replace(' ', "-").as_str(),
            &bases
        ),
        heading
    );
}

// Mutation that fails it: a heading in a path folded as a file's name is, which cuts it at its first
// dot; or the first of the two directories' files taken though it holds no such place.
#[test]
fn a_heading_keeps_its_dots_and_the_root_is_looked_in_where_the_nearer_file_has_no_such_place() {
    let (d, bases) = workspace();
    put(
        d.path(),
        "docs/dots.md",
        "# Homma\n\n## homma.toml\n\n## v0.2 notes\n",
    );
    assert_eq!(
        read("docs/dots.md#homma.toml", &bases),
        place("docs/dots.md", 3, "## homma.toml")
    );
    assert_eq!(
        read("dots.md#v0.2-notes", &bases),
        place("docs/dots.md", 5, "## v0.2 notes")
    );
    put(d.path(), "README.md", "1\n2\n3\n");
    put(d.path(), "docs/README.md", "one\n");
    assert_eq!(
        read("README.md:1", &bases),
        place("docs/README.md", 1, "one")
    );
    assert_eq!(read("README.md:3", &bases), place("README.md", 3, "3"));
}

// Mutation that fails it: a comment of a file that is no markdown read as a heading, which takes the
// search of a path of code for a place.
#[test]
fn a_comment_is_no_heading_and_a_file_of_other_letters_reads() {
    let (d, bases) = workspace();
    put(d.path(), "homma.toml", "# trunk\n[workspace]\n");
    assert_eq!(read("homma::trunk", &bases), Read::Nowhere);
    assert_eq!(read("homma.toml#trunk", &bases), Read::Nowhere);
    assert_eq!(read("homma::1", &bases), place("homma.toml", 1, "# trunk"));
    std::fs::write(d.path().join("docs/old.md"), b"caf\xe9\nlamp\n").unwrap();
    assert_eq!(
        read("docs/old.md:2", &bases),
        place("docs/old.md", 2, "lamp")
    );
}

// Mutation that fails it: the first of two entries given alone.
#[test]
fn a_name_two_files_carry_gives_both() {
    let (_d, bases) = workspace();
    let Read::Places(places) = read("docs::twice", &bases) else { panic!() };
    let paths: Vec<&str> = places.iter().map(|p| p.path.as_str()).collect();
    assert_eq!(paths, ["docs/twice.md", "docs/twice.txt"]);
}

// Mutation that fails it: a citation that names nothing taken for a word, git's directory read, or a
// place past the end of a file given.
#[test]
fn a_citation_of_no_place_is_told_from_a_word() {
    let (_d, bases) = workspace();
    for question in [
        "docs::nowhere",
        "docs::pier::no_such_heading",
        "docs::pier::99",
        "docs/pier.md:99",
        "docs/pier.md#nothing",
        "docs/none.md:3",
        "git::docs",
        "std::fs",
    ] {
        assert_eq!(read(question, &bases), Read::Nowhere, "{question}");
    }
    for question in [
        "",
        "pier",
        "the pier",
        "docs/pier.md",
        "Vec::new",
        "issue#12",
        "a:b",
        "pier.md:0",
        "docs::pier and more",
        "docs::{pier,twice}",
        "docs::*",
    ] {
        assert_eq!(read(question, &bases), Read::Not, "{question}");
    }
}

// Mutation that fails it: a step's number handed on as it is written, where 0 is one before the first
// line there is.
#[test]
fn a_line_is_counted_from_one_in_both_spellings() {
    let (d, bases) = workspace();
    put(d.path(), "docs/empty.md", "");
    for question in ["docs::pier::0", "docs::empty::0", "docs::empty::1", "empty.md:1"] {
        assert_eq!(read(question, &bases), Read::Nowhere, "{question}");
    }
    assert_eq!(read("docs/pier.md:0", &bases), Read::Not);
    // THE CONTROL: the first line is named, and an empty file by its name.
    assert_eq!(
        read("docs::pier::1", &bases),
        place("docs/pier.md", 1, "# The pier")
    );
    assert_eq!(read("docs::empty", &bases), place("docs/empty.md", 1, ""));
}

// Mutation that fails it: the column read as the line, or a second number that is no column taken for
// one.
#[test]
fn a_column_after_the_line_is_passed_over() {
    let (d, bases) = workspace();
    let line = place("docs/pier.md", 3, "It is long.");
    assert_eq!(read("docs/pier.md:3:1", &bases), line);
    assert_eq!(read("pier.md:3:12", &bases), line);
    for question in ["docs/pier.md:3:0", "docs/pier.md:3:x"] {
        assert_eq!(read(question, &bases), Read::Not, "{question}");
    }
    assert_eq!(read("docs/pier.md:0:3", &bases), Read::Nowhere);
    // THE CONTROL: a colon in a file's own name is the name's.
    put(d.path(), "docs/a:b.md", "one\n");
    assert_eq!(read("a:b.md:1", &bases), place("docs/a:b.md", 1, "one"));
}

// Mutation that fails it: a file read past the bound, a line or a heading cut by it given as if it were
// whole, or one that ends at it left out.
#[test]
fn a_file_is_read_no_further_than_the_bound() {
    let (d, mut bases) = workspace();
    put(
        d.path(),
        "docs/long.md",
        "one\ntwo\n# Three\n# Three more\nfive",
    );
    let mut bound = |n| {
        bases.max_bytes = NonZeroU64::new(n).unwrap();
        ["long.md:2", "long.md:3", "long.md:5", "long.md#three", "docs::long"]
            .map(|question| matches!(read(question, &bases), Read::Places(_)))
    };
    assert_eq!(bound(7), [false, false, false, false, true]);
    assert_eq!(bound(8), [true, false, false, false, true]);
    // Within `# Three`, and within `# Three more`, whose start reads as the heading before it.
    assert_eq!(bound(14), [true, false, false, false, true]);
    assert_eq!(bound(16), [true, true, false, true, true]);
    assert_eq!(bound(32), [true, true, false, true, true]);
    assert_eq!(bound(33), [true, true, true, true, true]);
    assert_eq!(bound(3), [false; 5]);
    bases.max_bytes = NonZeroU64::new(24).unwrap();
    assert_eq!(read("long.md#three-m", &bases), Read::Nowhere);
    // A block of settings that ends past the bound is read as text.
    put(d.path(), "docs/set.md", "---\na: b\n---\nLamp.\n");
    bases.max_bytes = NonZeroU64::new(12).unwrap();
    assert_eq!(read("docs::set", &bases), place("docs/set.md", 1, "---"));
    bases.max_bytes = NonZeroU64::new(19).unwrap();
    assert_eq!(read("docs::set", &bases), place("docs/set.md", 4, "Lamp."));
}

// Mutation that fails it: a file opened whose size is said to be nothing, as those of `/proc` say, of
// which the reading of one may not end.
#[cfg(target_os = "linux")]
#[test]
fn a_file_that_says_it_has_no_size_is_not_read() {
    let (_d, bases) = workspace();
    assert!(!std::fs::read("/proc/version").unwrap().is_empty());
    assert_eq!(read("/proc/version:1", &bases), Read::Nowhere);
}

// Mutation that fails it: git's own directory read by a path, or a path held to the workspace.
#[test]
fn a_path_is_read_where_it_points_but_in_no_directory_of_gits() {
    let (d, bases) = workspace();
    let outside = tempfile::tempdir().unwrap();
    put(outside.path(), "far.md", "elsewhere\n");
    put(d.path(), "README.md", "home\n");
    for question in [".git/docs.md:1", "../.git/docs.md:1", "../docs/../.git/docs.md:1"] {
        assert_eq!(read(question, &bases), Read::Nowhere, "{question}");
    }
    let far = outside.path().join("far.md").display().to_string();
    assert_eq!(
        read(&format!("{far}:1"), &bases),
        place(&far, 1, "elsewhere")
    );
    assert!(matches!(read("../README.md:1", &bases), Read::Places(_)));
}

// Mutation that fails it: the file asked of by how it is typed alone, or a question asked in a directory of
// git's refused what is under it.
#[cfg(unix)]
#[test]
fn a_link_into_gits_directory_names_no_place() {
    let (d, mut bases) = workspace();
    let git = d.path().join(".git");
    std::os::unix::fs::symlink(&git, d.path().join("docs/kept")).unwrap();
    std::os::unix::fs::symlink(git.join("docs.md"), d.path().join("docs/one.md")).unwrap();
    for question in ["kept/docs.md:1", "one.md:1", "docs/kept/docs.md:1"] {
        assert_eq!(read(question, &bases), Read::Nowhere, "{question}");
    }
    // THE CONTROL: a link to anything else is followed, and so is a path under where the question is asked.
    std::os::unix::fs::symlink(d.path().join("docs/pier.md"), d.path().join("docs/two.md"))
        .unwrap();
    assert_eq!(
        read("two.md:1", &bases),
        place("docs/two.md", 1, "# The pier")
    );
    bases.here = git;
    assert_eq!(read("docs.md:1", &bases), place(".git/docs.md", 1, "git's"));
}

// Mutation that fails it: the block read as text, whose first line is `---` and whose last words are a
// heading; one of the two forms left out; or a line between two rules further down taken for a block.
#[test]
fn a_file_is_named_after_the_settings_it_opens_with_and_no_heading_is_read_in_them() {
    let (d, bases) = workspace();
    for (name, rule) in [("dashes", "---"), ("pluses", "+++")] {
        let text = format!("{rule}\ntitle = lit\n{rule}\n\nThe lamp.\n\n## Lit\n");
        put(d.path(), &format!("docs/{name}.md"), &text);
        let file = format!("docs/{name}.md");
        assert_eq!(
            read(&format!("docs::{name}"), &bases),
            place(&file, 5, "The lamp.")
        );
        assert_eq!(
            read(&format!("docs::{name}::title_lit"), &bases),
            Read::Nowhere
        );
        assert_eq!(
            read(&format!("docs::{name}::lit"), &bases),
            place(&file, 7, "## Lit")
        );
        // THE CONTROL: a line of the block is named by its number.
        assert_eq!(
            read(&format!("docs::{name}::2"), &bases),
            place(&file, 2, "title = lit")
        );
    }
    // Closed by dots, and behind a byte order mark, with the ends of lines and the letters of others.
    put(d.path(), "docs/dots.md", "---\na: b\n...\nLamp.\n");
    assert_eq!(
        read("docs::dots", &bases),
        place("docs/dots.md", 4, "Lamp.")
    );
    put(
        d.path(),
        "docs/mark.md",
        "\u{feff}---\r\nnimi: y\u{f6}\r\n---\r\n\r\n# Lamppu\r\n",
    );
    assert_eq!(
        read("docs::mark", &bases),
        place("docs/mark.md", 5, "# Lamppu")
    );
    assert_eq!(read("docs/mark.md#nimi-y\u{f6}", &bases), Read::Nowhere);
    assert_eq!(
        read("docs::mark::1", &bases),
        place("docs/mark.md", 1, "---")
    );
    // One with no line in it is no block.
    put(d.path(), "docs/none.md", "---\n---\n\nLamp.\n");
    assert_eq!(read("docs::none", &bases), place("docs/none.md", 1, "---"));
    put(d.path(), "docs/only.md", "---\na: b\n---\n");
    assert_eq!(read("docs::only", &bases), place("docs/only.md", 1, "---"));
    put(d.path(), "docs/late.md", "\nOne.\n\n---\nLate\n---\n");
    assert_eq!(read("docs::late", &bases), place("docs/late.md", 1, ""));
    assert_eq!(
        read("docs::late::late", &bases),
        place("docs/late.md", 5, "Late")
    );
    // Another kind of file has no such block.
    put(d.path(), "docs/plain.txt", "---\na: b\n---\nlamp\n");
    assert_eq!(
        read("docs::plain", &bases),
        place("docs/plain.txt", 1, "---")
    );
}

// Mutation that fails it: a link followed out of the directory a step is looked for in.
#[cfg(unix)]
#[test]
fn a_step_follows_no_link() {
    let (d, bases) = workspace();
    let outside = tempfile::tempdir().unwrap();
    put(outside.path(), "secret.md", "elsewhere\n");
    std::os::unix::fs::symlink(outside.path(), d.path().join("away")).unwrap();
    assert_eq!(read("away::secret", &bases), Read::Nowhere);
}

#[test]
fn a_name_is_folded_as_a_step_is_written() {
    for (name, step) in [
        ("DESIGN.md.tmpl", "design"),
        (".shared", "shared"),
        ("Search-First.md", "search_first"),
        ("a  b--c", "a_b_c"),
        ("-edge-", "edge"),
    ] {
        assert_eq!(folded(name), step);
    }
}
