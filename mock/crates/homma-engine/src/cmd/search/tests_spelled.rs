//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! That no part of an answer moves the terminal it is printed on, whoever wrote that part.

use super::beside::BesideOut;
use super::current::Currency;
use super::files::{FileHit, FilesOut};
use super::out::{HitOut, IndexOut, SearchOut};
use crate::output::HumanRender;

/// `name` with an escape in it that clears a screen, and as it is to be printed.
fn moving(name: &str) -> String {
    format!("{name}\u{1b}[2J")
}

fn shown(name: &str) -> String {
    format!("{name}\\u{{1b}}[2J")
}

fn printed(out: &impl HumanRender) -> String {
    let mut text = Vec::new();
    out.render_human(&mut text).unwrap();
    String::from_utf8(text).unwrap()
}

fn hit() -> HitOut {
    HitOut {
        index:   moving("index"),
        path:    moving("path"),
        line:    3,
        class:   None,
        date:    None,
        age:     None,
        excerpt: moving("excerpt"),
        rank:    1,
        score:   1.0,
        copies:  vec![moving("copy")],
    }
}

fn index(answered: bool) -> IndexOut {
    IndexOut {
        name: moving("place"),
        file: String::new(),
        answered,
        documents: None,
        model: Some(moving("model")),
        meaning: false,
        written: None,
        currency: Some(Currency::Unknown {
            why: moving("why"),
        }),
        notes: vec![format!("{}\nits second line", moving("note"))],
    }
}

fn answer(hits: Vec<HitOut>, answered: bool) -> SearchOut {
    SearchOut {
        question: moving("question"),
        preset: Some(moving("preset")),
        filters: vec![moving("filter")],
        listing: false,
        cut: None,
        hits,
        beside: vec![BesideOut {
            preset: moving("group"),
            hits:   vec![hit()],
            notes:  vec![format!("{}\nits second line", moving("unasked"))],
            behind: vec![moving("old")],
        }],
        indexes: vec![index(answered)],
        summary: None,
        summary_note: Some(moving("summary")),
        uncited: Some(moving("uncited")),
    }
}

// Mutation that fails it: any one of the parts named printed as it is.
#[test]
fn each_part_of_an_answer_of_the_indexes_moves_no_terminal() {
    let with = printed(&answer(vec![hit()], true));
    let lines = [
        format!("{}  {}:3\n", shown("index"), shown("path")),
        format!(" {}\n", shown("excerpt")),
        format!(" also {}\n", shown("copy")),
        format!("BESIDE, by the preset `{}`\n", shown("group")),
        format!("  not asked: {}\n    its second line\n", shown("unasked")),
        format!("  {}\n", shown("old")),
        format!(
            "  {}  0 documents, `{}` vectors",
            shown("place"),
            shown("model")
        ),
        shown("why"),
        format!("    {}\n", shown("note")),
        format!("{}\n", shown("summary")),
        format!("{}\n", shown("uncited")),
    ];
    for line in &lines {
        assert!(with.contains(line), "{line:?}: {with:?}");
    }
    assert!(with.ends_with(" its second line\n"), "{with:?}");
    assert!(!with.contains('\u{1b}'), "{with:?}");
    for answered in [true, false] {
        let none = printed(&answer(Vec::new(), answered));
        for part in ["question", "preset", "filter", "place"] {
            assert!(none.contains(&shown(part)), "{part}: {none:?}");
        }
        assert!(!none.contains('\u{1b}'), "{none:?}");
    }
    // THE CONTROL: the document has each as it is, which its own form writes as an escape.
    let json = serde_json::to_value(answer(vec![hit()], true)).unwrap();
    assert_eq!(json["hits"][0]["path"], moving("path"));
    assert_eq!(json["indexes"][0]["name"], moving("place"));
}

// Mutation that fails it: any one of the parts named printed as it is.
#[test]
fn each_part_of_an_answer_of_the_files_moves_no_terminal() {
    let files = |hits| {
        FilesOut {
            question: moving("question"),
            form: "prose",
            dir: moving("dir"),
            hits,
            cut: None,
            unread: vec![moving("unread")],
            uncited: Some(moving("uncited")),
        }
    };
    let none = printed(&files(Vec::new()));
    for part in ["question", "dir", "unread", "uncited"] {
        assert!(none.contains(&shown(part)), "{part}: {none:?}");
    }
    let one = printed(&files(vec![FileHit {
        path: moving("path"),
        line: Some(3),
        text: Some(moving("text")),
    }]));
    assert!(
        one.contains(&format!("{}:3: {}\n", shown("path"), shown("text"))),
        "{one:?}"
    );
    assert!(
        !format!("{none}{one}").contains('\u{1b}'),
        "{none:?}{one:?}"
    );
}
