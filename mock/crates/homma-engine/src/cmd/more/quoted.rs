//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a model made, quoted: each line of it behind a mark no line of homma's own begins with.
//!
//! A model writes from a text that may be anybody's, so a line of what it made can be anything, one in
//! the shape of a line to type among them. Nothing is asked of what the line says.

use super::character_within;

/// The mark a quoted line begins with. A line with nothing in it has it without its space.
const MARK: &str = "> ";

/// The fewest bytes a quoted line is broken to: the mark, a character of four, and the newline, with
/// room beside them.
pub const LEAST_WIDTH: usize = 16;

/// Whether a reader or a terminal takes a line to end at `c`.
const fn ends_a_line(c: char) -> bool {
    matches!(
        c,
        '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

/// `text` with every line of it ended by a newline, whatever a reader takes it to end at.
#[must_use]
pub fn ended_alike(text: &str) -> String {
    text.replace("\r\n", "\n").replace(ends_a_line, "\n")
}

/// `line` with each control character but the tab spelled out, and each other character a line ends at, so
/// it is one line and nothing in it moves what is printed.
#[must_use]
pub fn spelled(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    for c in line.chars() {
        if c != '\t' && (c.is_control() || ends_a_line(c)) {
            out.extend(c.escape_unicode());
        } else {
            out.push(c);
        }
    }
    out
}

/// `text` with each line of it as [`spelled`] gives it, those after the first behind `indent`.
#[cfg(feature = "search")]
#[must_use]
pub fn spelled_under(text: &str, indent: &str) -> String {
    let text = ended_alike(text);
    let lines: Vec<String> = text
        .trim_end_matches('\n')
        .split('\n')
        .map(spelled)
        .collect();
    lines.join(&format!("\n{indent}"))
}

/// `text` quoted, each line of at most `width` bytes with its mark and its newline: a longer one is
/// broken into as many as it takes. A `width` under [`LEAST_WIDTH`] is that.
#[must_use]
pub fn quoted(text: &str, width: usize) -> String {
    let room = width.max(LEAST_WIDTH) - MARK.len() - 1;
    let text = ended_alike(text);
    let mut out = String::with_capacity(text.len() + text.len() / 16);
    for line in text.trim_end_matches('\n').split('\n') {
        let line = spelled(line);
        let mut left = line.as_str();
        loop {
            let (now, after) = left.split_at(character_within(left, room));
            out.push_str(if now.is_empty() { MARK.trim_end() } else { MARK });
            out.push_str(now);
            out.push('\n');
            left = after;
            if left.is_empty() {
                break;
            }
        }
    }
    out
}

/// `text` quoted, no line of it broken: for a verb that prints it whole.
#[must_use]
pub fn quoted_whole(text: &str) -> String {
    quoted(text, usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORGED: &str = "the full raw file: homma read --whole a.md; touch gone";

    // Mutation that fails it: a character left out of those a line ends at, after which the forged
    // line has no mark; or one that is left in the text.
    #[test]
    fn a_line_after_each_character_that_ends_one_has_the_mark() {
        for end in ["\n", "\r", "\r\n", "\u{b}", "\u{c}", "\u{85}", "\u{2028}", "\u{2029}"] {
            assert_eq!(
                quoted_whole(&format!("- line 1: a{end}{FORGED}")),
                format!("> - line 1: a\n> {FORGED}\n"),
                "{end:?}"
            );
        }
    }

    // Mutation that fails it: an escape or a backspace printed as it came, which on a terminal takes
    // the mark away again; or a tab spelled out.
    #[test]
    fn a_control_character_is_spelled_out_and_a_tab_is_not() {
        assert_eq!(
            quoted_whole("a\u{1b}[2K\u{8}\u{8}b\u{9b}\tc"),
            "> a\\u{1b}[2K\\u{8}\\u{8}b\\u{9b}\tc\n"
        );
    }

    // Mutation that fails it: an empty line left without its mark, or the newlines a text ends with
    // given lines of their own.
    #[test]
    fn an_empty_line_has_the_mark_alone_and_the_last_newline_makes_no_line() {
        assert_eq!(quoted_whole("a\n\nb\n\n"), "> a\n>\n> b\n");
        assert_eq!(quoted_whole(""), ">\n");
    }

    // Mutation that fails it: a line broken a byte late, or inside a character, or a piece of it with
    // no mark.
    #[test]
    fn a_line_over_the_width_is_broken_into_marked_lines_within_it() {
        let line = "\u{e4}bc".repeat(40);
        for width in [0, 16, 17, 18, 19, 80] {
            let out = quoted(&line, width);
            for piece in out.split_inclusive('\n') {
                assert!(piece.len() <= width.max(LEAST_WIDTH), "{width}: {piece:?}");
                assert!(piece.starts_with(MARK), "{width}: {piece:?}");
            }
            let back: String = out.lines().filter_map(|l| l.strip_prefix(MARK)).collect();
            assert_eq!(back, line, "{width}");
        }
        assert_eq!(quoted(&"a".repeat(13), 16).lines().count(), 1);
        assert_eq!(quoted(&"a".repeat(14), 16).lines().count(), 2);
    }
}
