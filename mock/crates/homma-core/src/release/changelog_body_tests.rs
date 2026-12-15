//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The forge release body made of a changelog block under a bound: the block
//! whole where it fits, else its head cut at a line and closed by the line
//! that says where the whole block is, counted in bytes.

use std::num::NonZeroU64;

use homma_api::Version;

use super::super::git::Subject;
use super::*;

const FILE: &str = "CHANGELOG.md";
const TAG: &str = "v0.2.0";

fn bound(n: usize) -> NonZeroU64 {
    NonZeroU64::new(n as u64).unwrap()
}

fn commit(sha: &str, subject: String) -> Subject {
    Subject {
        sha: sha.into(),
        subject,
        pr: None,
    }
}

/// A block of two groups and ten lines of commits, each of its own length.
fn long_block() -> String {
    let mut subjects = Vec::new();
    for i in 0 .. 8 {
        let sha = format!("s{i}");
        let subject = format!("feat: {}", "x".repeat(10 + 3 * i));
        subjects.push(commit(&sha, subject));
    }
    subjects.push(commit("f0", "fix: the one".into()));
    subjects.push(commit("f1", "fix: and another one".into()));
    block(&Version::new(0, 2, 0), "2026-09-02", &subjects)
}

/// The closing line a cut body of the repository's file ends in.
fn closing() -> String {
    format!("The whole block is in `{FILE}` at `{TAG}`.")
}

/// A cut body before its closing line, and that line.
fn parts(text: &str) -> (&str, &str) {
    text.rsplit_once("\n\n")
        .expect("a cut body ends in a blank line and a closing line")
}

#[test]
fn a_block_within_the_bound_is_the_release_body_byte_for_byte() {
    // Mutation: the closing line added to every body.
    let b = long_block();
    let whole = b.trim_end();
    let kept = body(&b, FILE, TAG, bound(b.len())).unwrap();
    assert_eq!(kept.text, whole);
    assert!(!kept.cut);
    let roomy = body(&format!("{b}\n\n"), FILE, TAG, bound(b.len() + 100)).unwrap();
    assert_eq!(roomy.text, whole, "trailing blank lines are dropped");
    assert!(!roomy.cut);
    let tight = body(&b, FILE, TAG, bound(whole.len() - 1)).unwrap();
    assert!(tight.cut, "one byte under the block is a cut");
}

#[test]
fn a_block_over_the_bound_is_cut_at_a_line_and_closed_by_the_line_naming_the_file_at_the_tag() {
    // Mutations: a cut at a byte inside a line; the closing line left out of the count, so a
    // body is over the bound; a cut one line shorter than the longest that fits.
    let b = long_block();
    let lines: Vec<&str> = b.trim_end().split('\n').collect();
    let closing = closing();
    let mut tried = 0;
    for (i, line) in lines.iter().enumerate().skip(1) {
        if line.is_empty() {
            continue;
        }
        let head = lines[..= i].join("\n");
        let needs = head.len() + 2 + closing.len();
        if needs >= b.trim_end().len() {
            break;
        }
        // exactly the room for these lines, and one byte less
        let fits = body(&b, FILE, TAG, bound(needs)).unwrap();
        assert_eq!(fits.text, format!("{head}\n\n{closing}"), "line {i}");
        assert!(fits.cut && fits.text.len() == needs, "line {i}");
        let less = body(&b, FILE, TAG, bound(needs - 1)).unwrap();
        let (shorter, last) = parts(&less.text);
        assert_eq!(last, closing);
        assert!(less.text.len() < needs, "line {i}");
        assert!(head.starts_with(shorter), "{shorter:?} heads {head:?}");
        assert!(shorter.len() < head.len(), "line {i}");
        let next = b.as_bytes().get(shorter.len());
        assert_eq!(next, Some(&b'\n'), "the cut ends a line: {shorter:?}");
        tried += 1;
    }
    assert!(tried >= 8, "tried {tried} commit lines");
}

#[test]
fn the_bound_counts_bytes_and_not_characters() {
    // Mutation: the characters of the block counted against the bound.
    let line = format!("- {}", "é".repeat(30));
    let b = format!("## 1.0.0 (d)\n\n### feat\n\n{line}\n{line}\n");
    assert!(b.trim_end().chars().count() <= 140 && b.trim_end().len() > 140);
    let got = body(&b, FILE, "v1.0.0", bound(140)).unwrap();
    assert!(got.cut, "the characters fit and the bytes do not");
    assert!(got.text.len() <= 140, "{} bytes", got.text.len());
    assert!(got.text.contains(&line), "the first line is kept whole");
    assert_eq!(got.text.matches(&line).count(), 1, "and the second is not");
}

#[test]
fn an_own_lines_cut_body_names_the_members_changelog_file() {
    // Mutation: `CHANGELOG.md` written for every line, the root's file.
    assert_eq!(file_in("."), "CHANGELOG.md");
    assert_eq!(file_in("crates/a"), "crates/a/CHANGELOG.md");
    let b = long_block();
    let file = file_in("crates/a");
    let got = body(&b, &file, "a-v0.2.0", bound(b.trim_end().len() - 1)).unwrap();
    let closing = "The whole block is in `crates/a/CHANGELOG.md` at `a-v0.2.0`.";
    let want = format!("\n\n{closing}");
    assert!(got.text.ends_with(&want), "{}", got.text);
}

#[test]
fn a_bound_under_the_heading_and_the_closing_line_is_refused_with_both_numbers() {
    // Mutation: a body over the bound returned, the heading cut or the closing line alone.
    let b = long_block();
    let heading = b.lines().next().unwrap();
    let needs = heading.len() + 2 + closing().len();
    let err = body(&b, FILE, TAG, bound(needs - 1)).unwrap_err();
    assert_eq!(err, BoundTooSmall {
        bound: needs as u64 - 1,
        needs: needs as u64,
    });
    let at = body(&b, FILE, TAG, bound(needs)).unwrap();
    assert_eq!(at.text.lines().next(), Some(heading));
    assert_eq!(at.text.len(), needs, "heading and closing only");
}
