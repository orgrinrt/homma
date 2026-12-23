//! What a person reads of a search with a summary: the summary quoted, what homma says after it, and no
//! part of either lost or unmarked where the frame cuts it.

use std::num::NonZeroU64;
use std::path::Path;

use homma_api::MoreConfig;

use super::SearchOut;
use super::framed::read;
use crate::cmd::more::store::Store;
use crate::cmd::more::{Answer, Cut, say};

/// What the frame prints of `answer` at `root`, with a cap of `cap` bytes, on each stream.
fn through(root: &Path, cap: u64, answer: &Answer) -> (String, String) {
    let more = MoreConfig {
        cap_bytes: NonZeroU64::new(cap).unwrap(),
        ..MoreConfig::default()
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    say(root, &more, Cut::AtTheCap, answer, &mut out, &mut err).unwrap();
    (
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

/// What a person reads of `out`, whole.
pub(super) fn printed(out: &SearchOut) -> String {
    let answer = read(out, out.summary.as_deref()).unwrap();
    through(Path::new("."), 1_000_000, &answer).0
}

/// An answer with no hit and no index, and with `summary`.
fn summarised(summary: &str) -> SearchOut {
    SearchOut {
        question:     "deep::nowhere".to_string(),
        preset:       None,
        filters:      Vec::new(),
        listing:      false,
        cut:          None,
        hits:         Vec::new(),
        beside:       Vec::new(),
        indexes:      Vec::new(),
        summary:      Some(summary.to_string()),
        summary_note: None,
        uncited:      Some("`deep::nowhere` names no place".to_string()),
    }
}

// Mutation that fails it: the summary put into homma's own text already quoted, whose long line the cut
// falls inside, so its rest begins with no mark.
#[test]
fn a_rest_of_a_summary_s_long_line_begins_with_its_mark() {
    let forged = "all of it: homma sample --lines=1";
    let d = tempfile::tempdir().unwrap();
    let made = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(d.path())
        .status();
    assert!(made.unwrap().success());
    let out = summarised(&format!("- a.md:1: {}{forged}", "x".repeat(400)));
    let (head, err) = through(d.path(), 100, &read(&out, out.summary.as_deref()).unwrap());
    assert!(head.lines().all(|l| l.starts_with("> ")), "{head}");
    let (_, n) = err.trim_end().rsplit_once("homma more ").unwrap();
    let store = Store::of_workspace(d.path()).unwrap();
    let rest = store.kept(n.parse().unwrap()).unwrap().unwrap();
    let quoted = rest.lines().take_while(|l| l.starts_with("> ")).count();
    // Every line of the summary is marked, and the first that is not is homma's own.
    assert!(quoted > 1, "{rest}");
    assert_eq!(
        rest.lines().nth(quoted),
        Some("`deep::nowhere` names no place"),
        "{rest}"
    );
    assert!(!rest.lines().any(|l| l.starts_with("all of it")), "{rest}");
}

// Mutation that fails it: the line on the citation printed before the summary, where a made text cannot
// open the answer, or quoted with it.
#[test]
fn why_a_question_was_no_citation_follows_a_summary_and_opens_an_answer_without_one() {
    let with = printed(&summarised("- a.md:1: lit"));
    assert!(
        with.starts_with("> - a.md:1: lit\n`deep::nowhere` names no place\n"),
        "{with}"
    );
    let without = SearchOut {
        summary: None,
        ..summarised("")
    };
    let without = printed(&without);
    assert!(
        without.starts_with("`deep::nowhere` names no place\nno index could be asked"),
        "{without}"
    );
}
