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

// Mutation that fails it: a form of a place let through for being none of those looked for.
#[test]
fn nothing_in_prose_reads_as_a_place_that_no_quote_names() {
    let inputs = inputs();
    let quotes = held("- 1:1: alpha", &inputs).unwrap();
    let prose = |text| with_places(text, &quotes, &inputs);
    assert_eq!(
        prose("so [1:1], at 12:30 and 9:15 [see it]."),
        Ok("so [one:1], at 12:30 and 9:15 [see it].".to_string())
    );
    for refused in [
        "[1:2]",
        "[1]",
        "[ 1:9 ]",
        "[input 1:1]",
        "[1:1-2]",
        "[1:1; 1:1]",
        "[one:1]",
        "[one:99]",
        "(1:1)",
        "at 1:1",
        "one:7",
        "- one:7: alpha",
        "- 1:1: alpha",
        "[1:1, 2:1]",
        "[1:1",
    ] {
        assert!(prose(refused).is_err(), "{refused}");
    }
    assert!(prose("someone:7 and one: 7").is_ok());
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
