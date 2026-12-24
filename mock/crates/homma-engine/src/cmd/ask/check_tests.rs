//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::super::tests::inputs;
use super::*;

// Mutation that fails it: marks taken two by two wherever they stand, so what one hides inside another
// is held by nobody.
#[test]
fn an_answer_is_prose_and_quoted_text_or_it_is_refused() {
    let quoted = |answer| {
        pieces(answer).map(|pieces| {
            pieces
                .into_iter()
                .filter_map(|piece| {
                    match piece {
                        Piece::Quoted {
                            text,
                            ..
                        } => Some(text),
                        Piece::Prose(_) => None,
                    }
                })
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(quoted("none"), Ok(vec![]));
    assert_eq!(quoted("a \"b\" c \u{201c} d \u{201d}."), Ok(vec!["b", "d"]));
    assert_eq!(
        quoted("\u{ab}a\u{bb} \u{201e}b\u{201c} \u{201d}c\u{201d} \u{ff02}d\u{ff02}"),
        Ok(vec!["a", "b", "c", "d"])
    );
    for unpaired in [
        "a \"b",
        "a 5\" pipe and a 6\" one",
        "\"alpha \"is last\" first\"",
        "\u{201c}alpha \"is last\" first\u{201d}",
        "\u{201c}alpha \u{201c}is last\u{201d} first\u{201d}",
        "print(\"hi\"x)",
    ] {
        assert!(quoted(unpaired).is_err(), "{unpaired}");
    }
    let answer = "a \"b\" c \u{201c}d\u{201d}";
    let whole: String = pieces(answer)
        .unwrap()
        .iter()
        .map(|piece| {
            match piece {
                Piece::Prose(text)
                | Piece::Quoted {
                    marked: text,
                    ..
                } => *text,
            }
        })
        .collect();
    assert_eq!(whole, answer);
}

/// An answer of `prose` over two files in directories, resting on one quote of the first.
pub(super) fn over_paths(prose: &str) -> Result<String, String> {
    let inputs = [
        (
            "src/deep/one.md",
            "alpha\none.md:7 beta\nsee [other.md:5]\n",
        ),
        ("two.rs", "gamma\n"),
    ]
    .map(|(name, text)| {
        Input {
            name: name.to_string(),
            text: text.to_string(),
        }
    });
    printed(
        &format!("- 1:1: alpha\n- 1:2: one.md:7\nAnswer: {prose}"),
        &inputs,
    )
}

// Mutation that fails it: a pair in brackets let through where no quote names it, or where it stands
// beside something else.
#[test]
fn a_place_as_it_is_asked_for_is_one_a_quote_names_or_the_answer_is_refused() {
    let inputs = inputs();
    let quotes = held("- 1:1: alpha", &inputs).unwrap();
    let prose = |text| with_places(text, &quotes, &inputs);
    assert_eq!(prose("so [1:1]."), Ok("so [one:1].".to_string()));
    for refused in [
        "[1:2]",
        "[ 1:9 ]",
        "[input 1:1]",
        "[1:1-2]",
        "[1:1; 1:1]",
        "[1:1, 2:1]",
        "[1:1",
        "[7:1]",
        "[2:3, see 9]",
        "(1:1)",
        "( 1:1, 2:9 )",
        "- 1:1: alpha",
        "so\n  * 2:1: gamma",
    ] {
        assert!(prose(refused).is_err(), "{refused}");
    }
}

// Mutation that fails it: a name looked for as it was typed alone, in its own letters alone, or with
// nothing between it and its line; or what comes after a longer name passed over with it.
#[test]
fn a_line_of_an_input_by_its_name_refuses_the_answer() {
    for refused in [
        "src/deep/one.md:99",
        "one.md:99",
        "./one.md:99",
        "/home/a/src/deep/one.md:99",
        "One.MD:99",
        "`one.md`:99",
        "**one.md**:99",
        "_one.md_:99",
        "[one.md](one.md):99",
        "[one.md:99]",
        "\"one.md\":99",
        "one.md\u{ff1a}99",
        "one.md:L99",
        "one.md#L99",
        "one.md, line 99",
        "one.md line 99",
        "one.md at line 99",
        "one.md's line 99",
        "one.md (lines 9 and 10)",
        "line 99 of one.md",
        "line 99 of the file one.md",
        "lines 9 through 12 of one.md",
        "line 99 of `one.md`",
        "one.md \u{2014} line 99",
        "one.md - line 99",
        "one.md L99",
        "one.md:**99**",
        "one.md :99",
        "(line 99) of one.md",
        "`line 99` of one.md",
        "\u{8a73}\u{7d30}\u{306f}one.md:99\u{306b}",
        "x-one.md, line 3 of one.md",
        "[\"alpha\", 1:99]",
        "\r- 1:99: gamma",
        "lines 9-12 in `src/deep/one.md`",
        "two.rs:1",
        "line `99` of one.md",
        "line **99** of one.md",
        "line #99 of one.md",
        "line number 99 of one.md",
        "line [99] of one.md",
        "lines `9` and `12` of one.md",
        "line **no. 99** of one.md",
        "lines [9-12] of one.md",
        "one.md, lines (9 and 12)",
        "one.md, line [99]",
        "one.md:[99]",
        "one.md, line (no. 99)",
        "one.md:#99",
        "one.md (L99)",
        "one.md: `L99`",
        "one.md, line `99`",
        "one.md, line no. 99",
        "one.md at line # **99**",
    ] {
        let said = over_paths(&format!("beta, {refused}, is so [1:1]."));
        let why = said.expect_err(refused);
        assert!(why.contains("stands in it as a place"), "{refused}: {why}");
    }
}

// Mutation that fails it: every pair of numbers taken for a place, or every bracket with a digit in it.
#[test]
fn what_only_looks_like_a_place_stands_as_it_is() {
    for held in [
        "at 1:30 pm, 01:15 and 9:15",
        "at 2026-12-23T06:30:00Z, [2026-12-23 06:30] and [01:15]",
        "a ratio of 1:1 and 2:1",
        "127.0.0.1:8080, [127.0.0.1:8080] and [::1]:8080",
        "`[u8; 32]`, `x[0]` and `vec![1, 2]`",
        "[RFC 9110](https://example.org/a:1) and [v1.2]",
        "someone.md:7 and not-one.md:7",
        "one.md: 7 of them",
        "one.md's line `3 passed; 0 failed`",
        "one.md, line \"beta\"",
        "one.md, line \"7\"",
        "the line \"7\" in one.md",
        "one.md: \"7\"",
        "one.md:\"7\"",
        "one.md: lines (3 of them)",
        "one.md: line '7 beta'",
        "one.md has 3 lines, and two.rs 2 lines",
        "\"one.md:7\"",
        "\u{bb}alpha\u{ab} and \u{301d}beta\u{301e}",
    ] {
        let said = over_paths(&format!("{held} [1:1]."));
        assert_eq!(
            said,
            Ok(format!(
                "- src/deep/one.md:1: alpha\n- src/deep/one.md:2: one.md:7\n\nAnswer: {held} \
                 [src/deep/one.md:1]."
            ))
        );
    }
}

// Mutation that fails it: the first number of a place taken for that of a line of the file named before it.
#[test]
fn a_right_place_after_the_name_of_a_file_and_the_word_line_stands() {
    for held in [
        "one.md, line [1:1]",
        "one.md on line [1:1]",
        "one.md's line [1:1] holds alpha",
        "one.md, lines [1:1, 1:1]",
        "one.md: [1:1]",
        "one.md:[1:1]",
        "line [1:1] of one.md",
    ] {
        let said = over_paths(&format!("alpha is in {held}."));
        let printed = held.replace("1:1", "src/deep/one.md:1");
        assert!(
            said.as_ref()
                .is_ok_and(|said| said.ends_with(&format!("alpha is in {printed}."))),
            "{held}: {said:?}"
        );
    }
}

// Mutation that fails it: the first quote of a place taken for all of them.
#[test]
fn a_place_two_quotes_name_is_every_line_they_stand_on() {
    let said = "- 1:9: beta\n- 1:9: alpha again\nAnswer: beta [1:9].";
    assert_eq!(
        printed(said, &inputs()).unwrap(),
        "- one:2: beta\n- one:3: alpha again\n\nAnswer: beta [one:2, one:3]."
    );
}

// Mutation that fails it: the words the rules give held to their letters, so a capital one refuses an
// answer that is right.
#[test]
fn an_answer_that_the_inputs_do_not_answer_may_open_with_a_capital() {
    for said in ["Answer: not in the files.", "Answer: Not in the files; they name letters."] {
        assert_eq!(printed(said, &inputs()), Ok(said.to_string()));
    }
    for said in [
        "Answer: not in the filesystem.",
        "Answer: not",
        "Answer: \u{e4}\u{e4}\u{e4}\u{e4}\u{e4}\u{e4}\u{e4}\u{e4}",
    ] {
        assert!(printed(said, &inputs()).is_err(), "{said}");
    }
}

// Mutation that fails it: every line said in words refused, or a miscount let through beside the place it
// was corrected in.
#[test]
fn a_line_said_in_words_is_refused_where_a_quote_was_miscounted_on_it() {
    let miscounted = |answer: &str| {
        printed(
            &format!("- 1:3: beta\n- 2:1: gamma\nAnswer: {answer}"),
            &inputs(),
        )
    };
    for refused in [
        "beta is on line 3 [1:3].",
        "beta is on Line 3 [1:3].",
        "beta is on lines 1 and 3 [1:3].",
        "beta is on lines 3-4 [1:3].",
        "beta is on lines 2 to 3 [1:3].",
        "beta (L3) [1:3].",
        "beta is on lines 1 or 3 [1:3].",
        "beta is on lines 1 \u{2013} 3 [1:3].",
        "beta is on lines 1\u{2014}3 [1:3].",
        "beta is on lines 1 through 3 [1:3].",
        "beta is on lines 1 & 3 [1:3].",
        "beta is on lines 1, 2, and 3 [1:3].",
        "beta is on lines 1/3 [1:3].",
        "beta is on lines 2 [1:3] and 3 [1:3].",
        "beta is on lines `1` and `3` [1:3].",
        "beta is on line 1-3 [1:3].",
        "beta is on line **3** [1:3].",
        "beta is on line `3` [1:3].",
        "beta is on line number 3 [1:3].",
        "beta is on line no. 3 [1:3].",
        "beta is on line #3 [1:3].",
        "beta (L1-L3) [1:3].",
        "beta is on line 1 to 3 [1:3].",
        "beta is on line 1 through 3 [1:3].",
        "beta is on line 1 - 3 [1:3].",
        "beta is on line 1 \u{2013} 3 [1:3].",
        "beta is on lines no. 1 and no. 3 [1:3].",
        "beta is on lines #1 and #3 [1:3].",
        "_beta is on line 3_ [1:3].",
        "_lines 1 and 3_ hold beta [1:3].",
        "beta is at _L3_, `L3` [1:3].",
        "beta is on lines 1, 2 or 3 [1:3].",
        "beta is on line # 3 [1:3].",
        "beta is on lines # 1 and # 3 [1:3].",
        "beta is on line number `3` [1:3].",
        "beta is on line number **3** [1:3].",
        "beta is on line no. `3` [1:3].",
        "beta is on line #`3` [1:3].",
        "line 3 is beta [1:3].",
        "a:line 3 is beta [1:3].",
    ] {
        let why = miscounted(refused).expect_err(refused);
        assert!(why.contains("stands on another line"), "{refused}: {why}");
    }
    for held in [
        "beta is on line 2",
        "line 30, line 13 and XL3",
        "a line of 3",
        "it has 3 lines",
        "on line 2, 3 times",
        "on line 1, 3 of 5 pass",
        "on line 2\n- 3 others",
        "other.rs:L3 and other.rs#L3",
        "on L1/L3, .L3, x-L3 and $L3",
        "line 3,000 and line 3.2",
        "line numbers 3 and 4, line no 3",
        "the third line, line three, line 3rd and row 3",
        "total lines: 3, line: 3",
        "the last line `3 passed; 0 failed`",
        "lines between 3 and 80 characters",
        "reads lines from 3 files, several lines (3 of them)",
        "`line3` and `line_3`",
        "it holds one more line\n3. gamma ends it",
        "it holds two lines\n- 3 others",
    ] {
        assert_eq!(
            miscounted(&format!("{held} [1:3].")),
            Ok(format!(
                "- one:2: beta\n- two:1: gamma\n\nAnswer: {held} [one:2]."
            ))
        );
    }
    // Another quote is on a third line, so the words may be of that one.
    let said = "- 1:3: beta\n- 1:3: alpha again\nAnswer: it is again on line 3 [1:3].";
    assert!(printed(said, &inputs()).is_ok());
    // A line of a text that says so is the text's own, in a quotation and out of one.
    let inputs = [Input {
        name: "log".to_string(),
        text: "end at line 30\nerror on line 3\nfailed\n\nbeta\n".to_string(),
    }];
    let said = "- 1:3: error on line 3\nAnswer: it says \"error on line 3\" [1:3].";
    assert!(printed(said, &inputs).is_ok());
    let own = "- 1:2: error on line 3\n- 1:3: beta\nAnswer: the error is on **Line 3** [1:2], and beta [1:3].";
    assert!(printed(own, &inputs).is_ok());
    for (quote, words) in [
        ("on line `3` here", "it is on line 3"),
        ("on **line 3** here", "it is on line `3`"),
    ] {
        let marked = [Input {
            name: "log".to_string(),
            text: format!("{quote}\nbeta\n"),
        }];
        let said = format!("- 1:1: {quote}\n- 1:3: beta\nAnswer: {words} [1:1], and beta [1:3].");
        assert!(printed(&said, &marked).is_ok(), "{words}");
    }
    for (quote, words) in [
        ("html3 is on", "beta (L3)"),
        ("the baseline 3 is ok", "beta is on line 3"),
        ("on line 3a here", "beta is on line 3"),
    ] {
        let other = [Input {
            name: "log".to_string(),
            text: format!("{quote}\nbeta\n"),
        }];
        let said = format!("- 1:1: {quote}\n- 1:3: beta\nAnswer: {words} [1:3, 1:1].");
        assert!(printed(&said, &other).is_err(), "{quote}");
    }
    let longer =
        "- 1:1: end at line 30\n- 1:3: beta\nAnswer: it ends [1:1], and beta is on line 3 [1:3].";
    assert!(printed(longer, &inputs).is_err());
}

// Mutation that fails it: a bracket read as a place only where the name of an input is in it.
#[test]
fn a_file_that_is_no_input_is_no_place_in_a_square_bracket() {
    for refused in [
        "[other.md:5]",
        "[ other.md:5 ]",
        "[src/other:5]",
        "[a b.rs:5]",
        "[other.md:L5]",
        "[other.md:5-7]",
        "[1:1, other.md:5]",
        "[other.md:5](other.md)",
        "[kept 4:1]",
        "[example.org:443]",
        "[`other.md:5`]",
        "[**other.md:5**]",
        "[`other.md`:5]",
        "[other.md:5 and b.rs:7]",
        "[b.rs; other.md:5]",
        "[other.md:40:5]",
        "[\"alpha\", other.md:5]",
        "[(other.md:5)]",
        "[other.md:5 (the end)]",
        "[other.md#L5]",
        "[other.md, line 5]",
        "[/a/Makefile:5]",
        "[Kept 4:1]",
        "`buf[self.at:10]`",
        "[library/postgres:16]",
        "[[1:1], other.md:5]",
        "[other.md:5, [1:1]]",
        "[src/app/[slug]/page.tsx:5]",
        "[line 5 of other.md]",
        "[see line 5 of other.md]",
        "[beta (line 5 of other.md)]",
        "[beta: line 5 of `src/other.md`]",
        "[\"alpha\", line 5 of other.md]",
        "[e.g. line 5 of other.md]",
        "[[1:1], line 5 of kept 4]",
        "[line 5 of [kept 4]]",
        "[[kept 4]:1]",
        "[line 5\u{2014}7 of other.md]",
        "[lines 5 through 7 of \u{bb}other.md\u{ab}]",
        "[lines 5-7 in `src/other.md`]",
        "[line 5 of src/Makefile]",
        "[line 5 of kept 4]",
        "[\"other.md\":5]",
        "[\"other.md\", line 5]",
        "[\u{201c}other.md\u{201d}:5]",
        "[https://example.org/a/other.md#L5]",
        "[file:///a/other.md:5]",
        "[[line 5] of other.md]",
        "[(line 5) of other.md]",
        "[`line 5` of other.md]",
        "[see [lines 5-7] in `src/other.md`]",
        "[line 5 of b.rs.]",
        "[b.rs. line 5]",
        "[0, 5) and [other.md:5]",
        "[other.md:5, 7)]",
        "[line `5` of other.md]",
        "[line **5** of other.md]",
        "[line #5 of other.md]",
        "[line [5] of other.md]",
        "[other.md, line `5`]",
        "[other.md:(5)]",
        "[other.md (L5)]",
        "[line 5 of App.Rst.]",
        "[App.Rst. line 5]",
        "[see (5, 9] of other.md:5]",
    ] {
        let why = over_paths(&format!("beta {refused} is so [1:1].")).expect_err(refused);
        assert!(why.contains("stands in it as a place"), "{refused}: {why}");
    }
    for held in [
        "other.md:5 and (other.md:5)",
        "[127.0.0.1:8080] and [v1.2]",
        "[localhost:8080] and [06:30]",
        "[a note: 5] and [see other.md]",
        "`x[a.len()]` and `x[n/8:9]`",
        "[http://localhost:8080] and [10/Oct/2026:13:55:36 +0000]",
        "[step 3/5:12] and [2026-12-23T06:30:00Z]",
        "[other.md has 5 lines] and line 5 of other.md",
        "[Node.js: 20], [req/s: 120], [and/or: 2 of 3] and [Europe/Helsinki 13:55]",
        "[i.e. line 1] and [e.g. line 2]",
        "[https://example.org:443]",
        "\"[other.md:5]\" and [see \"other.md:5\"]",
        "the range [0, 5) of other.md:5 is one",
        "(5, 9] and other.md:5 in [ -1 , 2.5 )",
        "[Ph.D. line 5], [M.Sc. line 5] and [U.S. line 5]",
    ] {
        let said = over_paths(&format!("{held} [1:1]."));
        assert!(
            said.as_ref().is_ok_and(|said| said.contains(held)),
            "{held}: {said:?}"
        );
    }
}

// Mutation that fails it: a half-open range paired with another one, with a right place or a quoted text
// between them.
#[test]
fn a_half_open_range_is_no_bracket_of_a_place() {
    for held in [
        "the range [0, 5) of other.md:5 is one [1:1] and (5, 9]",
        "[0, 5) holds a ratio of 1:1 and (5, 9] none [1:1]",
        "[0, 5) holds \"alpha\", 1:1 to (5, 9] [1:1]",
        "[-1, 2.5) of other.md:5 is one [1:1] and (+5, 9.5]",
    ] {
        let said = over_paths(held);
        let printed = held.replace("[1:1]", "[src/deep/one.md:1]");
        assert!(
            said.as_ref().is_ok_and(|said| said.ends_with(&printed)),
            "{held}: {said:?}"
        );
    }
    // What a refusal names is the answer's own words, the range in them.
    for (refused, named) in [
        ("[1:9 [0, 5)]", "`1:9 [0`"),
        ("[\"alpha\", 1:99 (5, 9]]", "`[\"alpha\", 1:99 (5, 9]]`"),
        (
            "[\u{201c}alpha\u{201d} 1:99]",
            "`[\u{201c}alpha\u{201d} 1:99]`",
        ),
        ("[other.md:5 [0, 5)]", "`[other.md:5 [0, 5)]`"),
    ] {
        let why = over_paths(&format!("{refused} [1:1].")).expect_err(refused);
        assert!(why.contains(named), "{refused}: {why}");
    }
    for refused in ["[1:2, 5)]", "[0, 5) and [1:3]", "[1:2 (5, 9]]"] {
        assert!(
            over_paths(&format!("{refused} [1:1].")).is_err(),
            "{refused}"
        );
    }
}

// Mutation that fails it: a stop inside the marks left out of what is held, or the marks of a code span or
// an apostrophe held as a quotation.
#[test]
fn only_double_quotes_hold_a_text_and_they_hold_all_of_it() {
    for refused in ["\"alpha.\"", "\"alpha,\"", "\"Alpha\"", "\u{201c}alpha.\u{201d}"] {
        let why = over_paths(&format!("it says {refused} [1:1].")).expect_err(refused);
        assert!(why.contains("which no input holds"), "{refused}: {why}");
    }
    for held in [
        "'omega'",
        "\u{2018}omega\u{2019}",
        "`omega`",
        "\u{300c}omega\u{300d}",
        "\u{300e}omega\u{300f}",
        "\"alpha\".",
    ] {
        let said = over_paths(&format!("it says {held} [1:1]."));
        assert!(
            said.as_ref().is_ok_and(|said| said.contains(held)),
            "{held}: {said:?}"
        );
    }
}
