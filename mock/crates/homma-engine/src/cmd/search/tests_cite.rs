//! A question that is a citation: each spelling, what a step names, and what is no citation.

use std::path::Path;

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
        "---\n---\n\n# Search first\n",
    );
    put(d.path(), "docs/twice.md", "one\n");
    put(d.path(), "docs/twice.txt", "two\n");
    put(d.path(), ".git/docs.md", "git's\n");
    let bases = Bases {
        here:    d.path().join("docs"),
        root:    Some(d.path().to_path_buf()),
        corpora: vec![("rules".to_string(), d.path().join(".shared/rules"))],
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
    let whole = place(".shared/rules/Search-First.md.tmpl", 1, "---");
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
