//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma read` of a long file of code, by the built engine: its outline, or why it has none.
#![cfg(unix)]

mod support;

use support::reading::{Said, Space, WHOLE, text_of};

/// `items` and after them a function whose body makes the text of exactly `bytes` bytes.
fn rust_of(items: &str, bytes: usize) -> String {
    let (head, tail) = (format!("{items}fn last() {{\n    // "), "\n}\n");
    let fill = "x".repeat(bytes - head.len() - tail.len());
    format!("{head}{fill}{tail}")
}

/// The document of `path` in `space`.
fn document(space: &Space, path: &str) -> serde_json::Value {
    let said = space.run(&space.root, &["--output", "json", "read", path]);
    assert_eq!(said.code, Some(0), "{said:?}");
    serde_json::from_str(&said.out).unwrap_or_else(|e| panic!("{e}: {said:?}"))
}

/// The outline of `items`, less the line of the function that makes the file long.
fn outline_of(items: &str) -> String {
    let space = Space::new();
    space.holds("a.rs", &rust_of(items, WHOLE + 1));
    let document = document(&space, "a.rs");
    assert_eq!(document["form"], "outline", "{document}");
    let text = document["text"].as_str().unwrap();
    let (rest, last) = text.trim_end().rsplit_once('\n').unwrap();
    assert!(last.ends_with(" fn last()"), "{text}");
    format!("{rest}\n")
}

/// Why the long file `text` has no outline, once it is seen to go through the frame.
fn refused(text: &str) -> String {
    let space = Space::new();
    space.holds("a.rs", text);
    let said = space.read(&["a.rs"]);
    assert_eq!(said.code, Some(0), "{said:?}");
    assert!(
        text.starts_with(&said.out) && !said.out.is_empty(),
        "{said:?}"
    );
    let why: Vec<&str> = said
        .err
        .lines()
        .filter(|line| !line.contains("; the rest: homma more "))
        .collect();
    assert_eq!(why.len(), 1, "{said:?}");
    let document = document(&space, "a.rs");
    assert_eq!(document["form"], "whole");
    assert_eq!(document["text"], text);
    let note = document["note"].as_str().unwrap();
    assert_eq!(why[0], format!("homma: {note}"));
    note.strip_prefix("no outline of `a.rs`: ")
        .unwrap_or_else(|| panic!("{note}"))
        .to_string()
}

const TWO: &str = "\
/// The first.
#[derive(Debug)]
pub struct First {
    of: u8,
}

impl First {
    fn of(&self) -> u8 {
        self.of
    }
}

";

// Mutation that fails it: a model asked for a file of code, or an outline of a file of the threshold.
#[test]
fn a_long_file_of_rust_gives_its_items_and_one_of_the_threshold_is_whole() {
    let space = Space::new();
    let short = rust_of(TWO, WHOLE);
    space.holds("short.rs", &short);
    let said = space.read(&["short.rs"]);
    assert_eq!((said.out, said.err.as_str()), (short, ""));

    let long = rust_of(TWO, WHOLE + 1);
    space.holds("long.rs", &long);
    let said = space.read(&["long.rs"]);
    assert_eq!(
        said.out,
        "1-5 pub struct First\n7-11 impl First\n8-10   fn of(&self) -> u8\n13-15 fn last()\n\
         the lines of an item, here the first: homma read --lines=1-5 long.rs\n\
         the full raw file: homma read --whole long.rs\n"
    );
    assert_eq!(
        said.err,
        "homma: an outline, of 4 items in 5001 bytes and 15 lines\n"
    );
    assert_eq!(said.code, Some(0));
    assert!(space.calls().is_empty() && space.entries().is_empty());
}

// Mutation that fails it: lines counted from nothing, or the end of an item taken as the line after it.
#[test]
fn the_lines_of_each_item_print_it_and_the_first_choice_run_as_printed_prints_the_first() {
    let space = Space::new();
    let text = rust_of(TWO, 6000);
    space.holds("a b's.rs", &text);
    let said = space.read(&["a b's.rs"]);
    let ran = |typed: &str| {
        let out = std::process::Command::new("bash")
            .args(["--noprofile", "--norc", "-c"])
            .arg(format!(
                "{} {typed}",
                assert_cmd::cargo::cargo_bin("homma-engine").display()
            ))
            .current_dir(&space.root)
            .env("HOME", space.aside(""))
            .output()
            .unwrap();
        String::from_utf8(out.stdout).unwrap()
    };
    let printed: Vec<String> = said
        .out
        .lines()
        .filter_map(|line| line.split_once(": homma "))
        .map(|(_, typed)| ran(typed))
        .collect();
    let first: String = text.split_inclusive('\n').take(5).collect();
    assert_eq!(printed, [first, text.clone()]);

    let lines_of = |lines: &str| space.read(&["--lines", lines, "a b's.rs"]).out;
    assert_eq!(
        lines_of("8-10"),
        "    fn of(&self) -> u8 {\n        self.of\n    }\n"
    );
    assert!(lines_of("13-15").starts_with("fn last() {\n"));
    assert!(lines_of("13-15").ends_with("\n}\n"));
}

// Mutation that fails it: the text up to the body taken as it stands, or the attributes left in it.
#[test]
fn a_declaration_is_what_the_file_says_on_one_line_after_its_docs_and_attributes() {
    let items = "\
// A comment on it.
/// Its docs.
#[must_use]
// Another.
pub const fn over<
    'a,
    T: Copy,
>(
    /// The first.
    first: &'a T, // the first
    /* and */ second: T,
) -> &'a T
where
    T: Send,
{
    first
}

#[cfg(unix)]
unsafe impl<T> !Send for Held<T> {}
pub const LINES: [&str; 2] = [
    \"a; b\",
    \"c\",
];
static ONE: u8 = 1;
pub(crate) type Alias<T> = Result<T, ()>;
pub struct Pair<T>(pub T, u8)
where
    T: Copy;
impl<
    T
> Pair<T> {}
struct Bare(/* a */ u8);
const MORE: bool = 1 <<
    2
    > 3;
fn deep<
    T: Into<
        <U as X>::Y,
    >,
    F: for <'a> Fn(&'a T),
>() {}
const LESS: bool = N<4 && M > 2 ;
struct Held < T >(T);
";
    assert_eq!(
        outline_of(items),
        "\
2-17 pub const fn over<'a, T: Copy,>(first: &'a T, second: T,) -> &'a T where T: Send,
19-20 unsafe impl<T> !Send for Held<T>
21-24 pub const LINES: [&str; 2] = [\"a; b\", \"c\",]
25 static ONE: u8 = 1
26 pub(crate) type Alias<T> = Result<T, ()>
27-29 pub struct Pair<T>(pub T, u8) where T: Copy
30-32 impl<T> Pair<T>
33 struct Bare(u8)
34-36 const MORE: bool = 1 << 2 > 3
37-42 fn deep<T: Into<<U as X>::Y,>, F: for <'a> Fn(&'a T),>()
43 const LESS: bool = N<4 && M > 2
44 struct Held <T>(T)
"
    );
}

// Mutation that fails it: an item's lines taken from the comments a parser keeps with it.
#[test]
fn an_item_begins_with_its_docs_and_attributes_and_never_with_a_plain_comment() {
    let items = "\
// The licence.

const A: u8 = 1; // about the first
const B: u8 = 2;
// about the third
/// Its docs.
const C: u8 = 3;
/* about the fourth */ const D: u8 = 4;
";
    let outline = "\
3 const A: u8 = 1
4 const B: u8 = 2
6-7 const C: u8 = 3
8 const D: u8 = 4
";
    assert_eq!(outline_of(items), outline);
    assert_eq!(outline_of(&items.replace('\n', "\r\n")), outline);
}

// Mutation that fails it: a macro's call left out, so what it holds is missing with nothing said, or a call
// inside a body taken for an item.
#[test]
fn a_macro_called_where_an_item_may_stand_has_a_line() {
    let items = "\
thread_local! {
    static ONE: u8 = 1;
}
/// Its docs.
a::made !(fn hidden() {});
impl Of {
    delegate! {
        fn also();
    }
}
extern \"C\" {
    linked!();
}
mod inner {
    held![];
}
fn body() -> u8 {
    println!(\"a\");
    local! { fn never() {} }
    let _: typed!() = 1;
    vec![1][0]
}
";
    assert_eq!(
        outline_of(items),
        "\
1-3 thread_local!
4-5 a::made!
6-10 impl Of
7-9   delegate!
11-13 extern \"C\"
12   linked!
14-16 mod inner
15   held!
17-22 fn body() -> u8
"
    );
}

// Mutation that fails it: a kind left out of those an outline has, or an import, a field, a variant or a
// parameter among them.
#[test]
fn an_outline_has_every_kind_of_item_and_no_part_of_one() {
    let items = "\
use std::fmt;
extern crate core;
pub enum Either<const N: usize> { One(u8), Two { of: u8 } }
union Bits { a: u8, b: i8 }
pub trait Reads: Sized { type Of; const N: u8; fn read(self); }
extern \"C\" { fn away(); }
macro_rules! made { () => {}; }
macro made2($a:expr) { $a }
mod other;
mod inner {
    fn outer() {
        fn nested() {}
    }
}
";
    assert_eq!(
        outline_of(items),
        "\
3 pub enum Either<const N: usize>
4 union Bits
5 pub trait Reads: Sized
5   type Of
5   const N: u8
5   fn read(self)
6 extern \"C\"
6   fn away()
7 macro_rules! made
8 macro made2
9 mod other
10-14 mod inner
11-13   fn outer()
12     fn nested()
"
    );
}

// Mutation that fails it: a declaration cut by its bytes, which a character of three splits, or one of
// 160 characters cut.
#[test]
fn a_declaration_of_over_160_characters_is_cut_there() {
    let of = |chars: usize| format!("const A: &str = \"{}\"", "\u{20ac}".repeat(chars - 18));
    let at = of(160);
    assert_eq!(outline_of(&format!("{at};\n")), format!("1 {at}\n"));
    let over = of(161);
    let cut: String = over.chars().take(160).collect();
    assert_eq!(outline_of(&format!("{over};\n")), format!("1 {cut} ...\n"));
    let at_a_space = format!("const A: &str = \"{} a\"", "b".repeat(142));
    let outline = outline_of(&format!("{at_a_space};\n"));
    assert!(outline.ends_with("bbb ...\n"), "{outline}");
}

// Mutation that fails it: an outline of what was read past an error, which may leave an item out.
#[test]
fn a_file_with_no_outline_goes_through_the_frame_and_one_line_says_why() {
    let broken = rust_of("fn whole() {}\nfn broken( {}\n", 6000);
    assert_eq!(refused(&broken), "line 2 does not read as Rust 2024");
    assert_eq!(refused(&text_of(6000)), "line 1 does not read as Rust 2024");
    for (open, line) in [("/* never closed", 2), ("/* /* */", 2), ("const A: &str = \"open;", 2)] {
        let text = format!(
            "fn a() {{}}\n{open}\nfn b() {{}}\n// {}\n",
            "x".repeat(6000)
        );
        let why = format!("line {line} does not read as Rust 2024");
        assert_eq!(refused(&text), why, "{open}");
        assert_eq!(refused(text.trim_end()), why, "{open}");
    }
    // The parser counts the first of these and gives it no place in its tree.
    let unplaced = rust_of("fn a() {}\nfn b {}\nfn c() {}\n)\n", 6000);
    assert_eq!(refused(&unplaced), "line 2 does not read as Rust 2024");
    let early = "fn a( {}\nfn b() {}\n";
    for open in ["/* never closed", "const A: &str = \"open;"] {
        let text = format!("{}{open}\n", rust_of(early, 6000));
        assert_eq!(
            refused(&text),
            "line 1 does not read as Rust 2024",
            "{open}"
        );
    }
    for above in ["", "// a line\n"] {
        let text = format!("{above}/* the licence\n{}", rust_of("fn a() {}\n", 6000));
        let line = above.lines().count() + 1;
        assert_eq!(
            refused(&text),
            format!("line {line} does not read as Rust 2024")
        );
    }
    // The first of these stops the parser as well, and the second alone does.
    let reserved = rust_of("fn a() {\n    while let Some(g) = gen.next() {}\n}\n", 6000);
    assert_eq!(refused(&reserved), "line 2 does not read as Rust 2024");
    let script = rust_of("---\n[package]\n---\nfn a() {}\n", 6000);
    assert_eq!(refused(&script), "it has a form the parser does not hold");
    let shebang = format!("#!/bin/{}\n", "x".repeat(6000));
    assert_eq!(refused(&shebang), "it has no item");
    // The parser stops in the first line, so what is open further on is not said to be the first error.
    let stopped = format!(
        "const A: u8 = {}1{};\n{}/* open\n",
        "(".repeat(400),
        ")".repeat(400),
        rust_of("", 6000)
    );
    assert_eq!(refused(&stopped), "it nests deeper than the parser holds");
    let nested = format!("const A: u8 = {}1{};\n", "(".repeat(400), ")".repeat(400));
    assert_eq!(
        refused(&rust_of(&nested, 6000)),
        "it nests deeper than the parser holds"
    );
    let imports = format!("use a::b;\n// {}\n", "x".repeat(6000));
    assert_eq!(refused(&imports), "it has no item");
    let table: String = (0 .. 400)
        .map(|n| format!("const A{n}: u8 = 1;\n"))
        .collect();
    assert_eq!(
        refused(&table),
        "its outline would leave out too little of it"
    );
}

// Mutation that fails it: the mark read as text, which refuses a file that is right.
#[test]
fn a_byte_order_mark_and_a_missing_last_newline_refuse_nothing() {
    let space = Space::new();
    let text = rust_of("fn a() {}\n", 6000);
    space.holds("a.rs", &format!("\u{feff}{}", text.trim_end()));
    let outline = document(&space, "a.rs");
    assert_eq!(outline["text"], "1 fn a()\n2-4 fn last()\n");
}

// Mutation that fails it: an outline of over two caps printed whole.
#[test]
fn an_outline_of_over_two_caps_is_cut_and_its_rest_is_kept() {
    let space = Space::new();
    let items: String = (0 .. 40)
        .map(|n| format!("fn f{n}() {{ todo!(\"{n}\") }}\n"))
        .collect();
    space.holds("a.rs", &rust_of(&items, 9000));
    let Said {
        out,
        err,
        ..
    } = space.read(&["a.rs"]);
    assert!(out.starts_with("1 fn f0()\n2 fn f1()\n"), "{out}");
    assert!(!out.contains("fn f39()"), "{out}");
    assert!(
        out.ends_with("the full raw file: homma read --whole a.rs\n"),
        "{out}"
    );
    let (_, n) = err
        .lines()
        .find_map(|line| line.split_once("; the rest: homma more "))
        .unwrap_or_else(|| panic!("{err}"));
    let rest = space.run(&space.root, &["more", "--all", n]);
    assert!(rest.out.contains("40 fn f39()\n"), "{rest:?}");
}

// Mutation that fails it: the endings of a language asked before `prose`.
#[test]
fn a_name_that_prose_names_is_prose_whatever_language_has_its_ending() {
    let space = Space::with("\n[read]\nwhole_bytes = 5000\nprose = [\".said.rs\"]\n");
    let long = rust_of(TWO, 6000);
    space.holds("a.said.rs", &long);
    space.holds("a.rs", &long);
    assert_eq!(document(&space, "a.said.rs")["form"], "abstract");
    assert_eq!(space.calls().len(), 1);
    assert_eq!(document(&space, "a.rs")["form"], "outline");
    assert_eq!(space.calls().len(), 1);
}
