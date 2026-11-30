//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use std::path::Path;

use super::*;
use crate::cmd::capture::store::{
    Mark,
    Which,
    escaped,
    mentioned,
    scan,
    session_of,
    slug,
    transcript,
};
use crate::cmd::capture::transcript::{Transcript, read};

fn capture(source: Option<&str>, through: Option<&str>) -> String {
    let mut s = String::from("---\nwhen: 2026-09-24 17:00\nkind: unprompted\n");
    if let Some(v) = source {
        s.push_str(&format!("source: {v}\n"));
    }
    if let Some(v) = through {
        s.push_str(&format!("through: {v}\n"));
    }
    s.push_str(
        "tags: [chat]\n---\n\n# t\n\nsource: not-front-matter\nthrough: 2099-01-01T00:00:00Z\n",
    );
    s
}

#[test]
fn the_transcript_directory_is_the_path_with_every_other_character_a_dash() {
    assert_eq!(
        escaped(Path::new("/Users/me/Dev/glade-depot/patchwork")),
        "-Users-me-Dev-glade-depot-patchwork"
    );
    // Read off the harness's own directories: a dot and an underscore go too.
    assert_eq!(
        escaped(Path::new("/Users/me/.claude-worktrees/a_b")),
        "-Users-me--claude-worktrees-a-b"
    );
    assert_eq!(escaped(Path::new("/tmp/ä")), "-tmp--");
    // Counted in UTF-16 units, as the harness counts: two for a character
    // outside the basic plane, one for one inside it however many bytes.
    assert_eq!(escaped(Path::new("/a/😀/b")), "-a----b");
    assert_eq!(escaped(Path::new("/a/€/b")), "-a---b");
}

/// The spelling of `path`, split at the two hundredth unit: what is kept, and
/// what follows it.
fn spelled(path: &str) -> (String, String) {
    let s = escaped(Path::new(path));
    let (kept, rest) = s.split_at(s.len().min(200));
    (kept.to_string(), rest.to_string())
}

#[test]
fn a_spelling_past_two_hundred_units_is_cut_and_hashed_as_the_harness_does() {
    // The suffixes are what the harness's own functions give for these paths,
    // run under bun; the research note beside this round has the lines.
    let at_limit = format!("/Users/x/{}", "a".repeat(191));
    let (kept, rest) = spelled(&at_limit);
    assert_eq!(kept.len(), 200);
    assert_eq!(rest, "", "two hundred units exactly is kept whole");
    let cases = [
        (format!("/Users/x/{}", "a".repeat(192)), "-bl3lw3"),
        // A hash that stays positive, so the absolute value is not the only
        // arm the suite ever sees.
        (format!("/Users/x/{}", "b".repeat(192)), "-z6zuy5"),
        (format!("/Users/x/{}work", "b/".repeat(100)), "-lke7vy"),
        // Hashed over UTF-16 units of the path, not its bytes or its chars.
        (format!("/a/😀/{}", "é".repeat(250)), "-bc66i9"),
    ];
    for (path, suffix) in cases {
        let (kept, rest) = spelled(&path);
        assert_eq!(kept.len(), 200, "{path}");
        assert_eq!(rest, suffix, "{path}");
        // What is kept is the plain spelling's first two hundred units.
        assert!(
            path.encode_utf16()
                .map(|u| {
                    if u < 128 && (u as u8).is_ascii_alphanumeric() { u as u8 as char } else { '-' }
                })
                .take(200)
                .eq(kept.chars()),
            "{path}"
        );
    }
}

fn mark(line: usize, uuid: &str) -> Option<Mark> {
    Some(Mark {
        line,
        uuid: uuid.to_string(),
    })
}

#[test]
fn the_watermark_is_the_through_furthest_into_the_transcript_and_no_other_sessions() {
    // Stamped backwards, as a queued message is: `late` is written first and
    // carries the later time. The file order is what counts.
    let t = read(&lines(&[
        typed("late", "2026-09-24T12:00:00Z", "x"),
        typed("mid", "2026-09-24T11:00:00Z", "y"),
        typed("early", "2026-09-24T10:00:00Z", "z"),
    ]))
    .expect("reads");
    let dir = tempfile::tempdir().expect("a directory");
    let d = dir.path();
    std::fs::write(d.join("a.md"), capture(Some("s1"), Some("late"))).unwrap();
    std::fs::write(d.join("b.md"), capture(Some("s1"), Some("early"))).unwrap();
    std::fs::write(d.join("c.md"), capture(Some("s1"), Some("mid"))).unwrap();
    std::fs::write(d.join("z.md"), capture(Some("s2"), Some("mid"))).unwrap();
    // A capture written by hand names no session, and front-matter-looking
    // lines in a body are not front matter.
    std::fs::write(d.join("d.md"), capture(None, None)).unwrap();
    std::fs::write(d.join("e.txt"), capture(Some("s1"), Some("nowhere"))).unwrap();
    std::fs::write(d.join("f.md"), "no front matter at all\n").unwrap();
    assert_eq!(scan(d, "s1", &t).unwrap().mark, mark(2, "early"));
    assert_eq!(scan(d, "s2", &t).unwrap().mark, mark(1, "mid"));
    assert_eq!(scan(d, "s3", &t).unwrap().mark, None);
}

#[test]
fn a_store_that_is_not_there_yet_has_no_watermark() {
    let dir = tempfile::tempdir().expect("a directory");
    let t = Transcript::default();
    assert_eq!(
        scan(&dir.path().join("absent"), "s", &t).unwrap().mark,
        None
    );
}

#[test]
fn a_capture_of_the_session_with_a_through_the_transcript_lacks_is_refused_by_name() {
    let t = read(&lines(&[typed("a", "2026-09-24T10:00:00Z", "x")])).expect("reads");
    // No `through`, a time where a uuid belongs, and a uuid of some other
    // transcript or of a rewritten one.
    for bad in [None, Some("2026-09-24T10:00:00Z"), Some("b")] {
        let dir = tempfile::tempdir().expect("a directory");
        std::fs::write(dir.path().join("x.md"), capture(Some("s"), bad)).unwrap();
        let err = format!("{:#}", scan(dir.path(), "s", &t).expect_err("refused"));
        assert!(err.contains("x.md"), "{err}");
        // The same file under another session is none of this run's business.
        assert_eq!(scan(dir.path(), "other", &t).unwrap().mark, None);
    }
    // The control: the same file naming a line the transcript has.
    let dir = tempfile::tempdir().expect("a directory");
    std::fs::write(dir.path().join("x.md"), capture(Some("s"), Some("a"))).unwrap();
    assert_eq!(scan(dir.path(), "s", &t).unwrap().mark, mark(0, "a"));
}

#[test]
fn a_cut_transcript_passes_over_a_through_written_before_the_cut() {
    let cut = read(&lines(&[
        boundary("b", Some("gone")),
        typed("a", "2026-09-24T10:00:00Z", "x"),
        typed("c", "2026-09-24T11:00:00Z", "y"),
    ]))
    .expect("reads");
    assert!(cut.lost_start);
    let dir = tempfile::tempdir().expect("a directory");
    let d = dir.path();
    std::fs::write(d.join("x.md"), capture(Some("s"), Some("gone"))).unwrap();
    // Every capture before the cut: nothing in the file is captured yet.
    assert_eq!(scan(d, "s", &cut).unwrap().mark, None);
    // One capture inside the file is the mark, the one before the cut nothing.
    std::fs::write(d.join("y.md"), capture(Some("s"), Some("a"))).unwrap();
    assert_eq!(scan(d, "s", &cut).unwrap().mark, mark(1, "a"));
    // A capture with no `through` is refused in a cut transcript too.
    std::fs::write(d.join("z.md"), capture(Some("s"), None)).unwrap();
    let err = format!("{:#}", scan(d, "s", &cut).expect_err("refused"));
    assert!(err.contains("z.md"), "{err}");
}

#[test]
fn the_captures_passed_over_in_a_cut_transcript_are_counted() {
    let cut = read(&lines(&[
        boundary("b", Some("gone")),
        typed("a", "2026-09-24T10:00:00Z", "x"),
    ]))
    .expect("reads");
    let dir = tempfile::tempdir().expect("a directory");
    let d = dir.path();
    let passed = |s: &str| scan(d, s, &cut).unwrap().passed;
    assert_eq!(passed("s"), 0);
    std::fs::write(d.join("1.md"), capture(Some("s"), Some("gone"))).unwrap();
    std::fs::write(d.join("2.md"), capture(Some("s"), Some("also-gone"))).unwrap();
    // One the file holds is not passed over, and another session's is none of
    // this run's.
    std::fs::write(d.join("3.md"), capture(Some("s"), Some("a"))).unwrap();
    std::fs::write(d.join("4.md"), capture(Some("other"), Some("gone"))).unwrap();
    let got = scan(d, "s", &cut).unwrap();
    assert_eq!(got.passed, 2);
    assert_eq!(got.mark, mark(1, "a"));
}

#[test]
fn a_transcript_that_does_not_open_on_a_boundary_over_a_lost_line_still_refuses() {
    let missing_key = {
        let mut b = boundary("b", None);
        b.as_object_mut().unwrap().remove("logicalParentUuid");
        b
    };
    for t in [
        // A boundary naming no line it lost: the key null, and the key absent.
        vec![boundary("b", None), typed("a", "2026-09-24T10:00:00Z", "x")],
        vec![missing_key, typed("a", "2026-09-24T10:00:00Z", "x")],
        // One naming a line the file holds, as a local session's file carries
        // every compaction.
        vec![typed("a", "2026-09-24T10:00:00Z", "x"), boundary("b", Some("a"))],
        // First in the file, over a line the file holds: nothing is lost.
        vec![boundary("b", Some("a")), typed("a", "2026-09-24T10:00:00Z", "x")],
        // And one that is not the first line, whatever it names.
        vec![typed("a", "2026-09-24T10:00:00Z", "x"), boundary("b", Some("gone"))],
    ] {
        let t = read(&lines(&t)).expect("reads");
        assert!(!t.lost_start);
        let dir = tempfile::tempdir().expect("a directory");
        std::fs::write(dir.path().join("x.md"), capture(Some("s"), Some("gone"))).unwrap();
        let err = format!("{:#}", scan(dir.path(), "s", &t).expect_err("refused"));
        assert!(err.contains("x.md"), "{err}");
    }
}

/// A line of the agent's, naming the line before it by `parentUuid`.
fn agent_after(uuid: &str, parent: Option<&str>) -> serde_json::Value {
    serde_json::json!({
        "type": "assistant", "uuid": uuid, "parentUuid": parent,
        "timestamp": "2026-09-24T09:00:00Z", "isSidechain": false,
        "message": {"role": "assistant", "content": [{"type": "text", "text": "reply"}]},
    })
}

#[test]
fn a_file_cut_on_any_line_over_a_lost_one_passes_over_a_through_before_the_cut() {
    // The shape a file the harness cut inside one machine's life was found in:
    // an agent's line over a line the file lacks, a stop-hook summary after it,
    // and a compaction boundary over that summary, which the file holds.
    let summary = serde_json::json!({
        "type": "system", "subtype": "stop_hook_summary", "uuid": "h",
        "parentUuid": "y", "timestamp": "2026-09-24T09:00:00Z",
    });
    let cut = read(&lines(&[
        agent_after("y", Some("gone")),
        summary,
        boundary("b", Some("h")),
        typed("a", "2026-09-24T10:00:00Z", "x"),
    ]))
    .expect("reads");
    assert!(cut.lost_start);
    let dir = tempfile::tempdir().expect("a directory");
    let d = dir.path();
    std::fs::write(d.join("x.md"), capture(Some("s"), Some("earlier"))).unwrap();
    let got = scan(d, "s", &cut).expect("passed over, not refused");
    assert_eq!((got.mark, got.passed), (None, 1));
    // A capture inside the file is the mark.
    std::fs::write(d.join("y.md"), capture(Some("s"), Some("h"))).unwrap();
    assert_eq!(scan(d, "s", &cut).unwrap().mark, mark(1, "h"));
}

#[test]
fn a_file_whose_first_line_names_no_line_before_it_is_whole() {
    for first in [
        // The parent null, and the key absent.
        agent_after("y", None),
        {
            let mut v = agent_after("y", None);
            v.as_object_mut().unwrap().remove("parentUuid");
            v
        },
        // And one over a line the file holds further on, which nothing loses.
        agent_after("y", Some("a")),
    ] {
        let t = read(&lines(&[
            serde_json::json!({"type": "file-history-snapshot", "messageId": "m"}),
            first,
            typed("a", "2026-09-24T10:00:00Z", "x"),
        ]))
        .expect("reads");
        assert!(!t.lost_start);
        let dir = tempfile::tempdir().expect("a directory");
        std::fs::write(dir.path().join("x.md"), capture(Some("s"), Some("gone"))).unwrap();
        let err = format!("{:#}", scan(dir.path(), "s", &t).expect_err("refused"));
        assert!(err.contains("x.md"), "{err}");
    }
    // The control: the line with no uuid ahead of it is not what decides, so
    // the same file over a lost line is cut.
    let t = read(&lines(&[
        serde_json::json!({"type": "file-history-snapshot", "messageId": "m"}),
        agent_after("y", Some("gone")),
    ]))
    .expect("reads");
    assert!(t.lost_start);
}

#[test]
fn a_slug_keeps_letters_and_digits_and_one_dash_between() {
    assert_eq!(
        slug("Pausing goal polling, when blocked!").unwrap(),
        "pausing-goal-polling-when-blocked"
    );
    assert_eq!(
        slug("  --Lifebook's 2nd night--  ").unwrap(),
        "lifebook-s-2nd-night"
    );
    // Finnish and Swedish letters fold to the letter under them; anything
    // else outside ASCII is a separator.
    assert_eq!(slug("Käyttö").unwrap(), "kaytto");
    assert_eq!(slug("ÄÖ mix äöå").unwrap(), "ao-mix-aoa");
    assert_eq!(slug("naïve ß").unwrap(), "na-ve");
    for nothing in ["", "   ", "!!!", "ïß"] {
        assert!(slug(nothing).is_err(), "{nothing:?}");
    }
}

#[test]
fn a_long_slug_is_cut_at_a_word_and_never_past_sixty() {
    let long = "word ".repeat(40);
    let s = slug(&long).unwrap();
    assert!(s.len() <= 60, "{s}");
    assert!(s.ends_with("word") && !s.ends_with('-'), "{s}");
    // One word longer than the limit has no boundary and is cut at it.
    let one = "x".repeat(80);
    assert_eq!(slug(&one).unwrap().len(), 60);
}

fn which<'a>(named: Option<&'a str>, running: Option<&'a str>) -> Which<'a> {
    Which {
        named,
        running,
    }
}

/// A projects directory holding the workspace's own project directory `ws` and
/// a member repository's `member`, with times set rather than waited for, so a
/// filesystem with coarse stamps cannot tie them.
fn projects() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("a directory");
    let at = |name: &str, secs: u64| {
        let p = dir.path().join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        let f = std::fs::File::create(p).unwrap();
        f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs))
            .unwrap();
    };
    at("ws/new.jsonl", 2_000_000_000);
    at("ws/old.jsonl", 1_000_000_000);
    // The newest file of all is not a transcript.
    at("ws/newer.txt", 2_100_000_000);
    at("member/inside.jsonl", 3_000_000_000);
    // An id in both: the workspace's own copy is the one read.
    at("member/old.jsonl", 3_000_000_000);
    dir
}

#[test]
fn with_nothing_named_and_no_session_running_the_newest_of_the_workspace_is_read() {
    let d = projects();
    let d = d.path();
    // Not the member's, though it is newer: newest means in the workspace's.
    assert_eq!(
        transcript(d, "ws", which(None, None)).unwrap(),
        d.join("ws/new.jsonl")
    );
    assert_eq!(session_of(&d.join("ws/new.jsonl")).unwrap(), "new");
}

#[test]
fn the_session_running_is_read_over_a_newer_one() {
    let d = projects();
    let d = d.path();
    assert_eq!(
        transcript(d, "ws", which(None, Some("old"))).unwrap(),
        d.join("ws/old.jsonl")
    );
    // Started inside a member repository, it is found under that one's name.
    assert_eq!(
        transcript(d, "ws", which(None, Some("inside"))).unwrap(),
        d.join("member/inside.jsonl")
    );
}

#[test]
fn a_named_session_wins_over_the_running_one() {
    let d = projects();
    let d = d.path();
    assert_eq!(
        transcript(d, "ws", which(Some("new"), Some("old"))).unwrap(),
        d.join("ws/new.jsonl")
    );
    // By path, needing no projects directory at all.
    let by_path = d.join("ws/old.jsonl");
    assert_eq!(
        transcript(
            Path::new("/nowhere"),
            "ws",
            which(Some(by_path.to_str().unwrap()), Some("new"))
        )
        .unwrap(),
        by_path
    );
}

#[test]
fn an_id_found_nowhere_is_refused_rather_than_replaced() {
    let d = projects();
    let d = d.path();
    for w in [which(Some("absent"), None), which(None, Some("absent"))] {
        let err = format!("{:#}", transcript(d, "ws", w).expect_err("no such"));
        assert!(err.contains("absent"), "{err}");
    }
}

#[test]
fn no_transcripts_at_all_is_refused_with_what_to_do() {
    let dir = tempfile::tempdir().expect("a directory");
    std::fs::create_dir(dir.path().join("ws")).unwrap();
    let empty = format!(
        "{:#}",
        transcript(dir.path(), "ws", which(None, None)).expect_err("empty")
    );
    assert!(empty.contains("--session"), "{empty}");
    let absent = format!(
        "{:#}",
        transcript(dir.path(), "x", which(None, None)).expect_err("absent")
    );
    assert!(absent.contains("--session"), "{absent}");
}

#[test]
fn a_mentioned_path_counts_only_where_it_exists_under_the_root() {
    let dir = tempfile::tempdir().expect("a directory");
    let root = dir.path();
    std::fs::create_dir_all(root.join(".shared/state")).unwrap();
    std::fs::write(root.join(".shared/state/arc.md"), "").unwrap();
    std::fs::write(root.join("README.md"), "").unwrap();
    let outside = tempfile::tempdir().expect("another");
    std::fs::write(outside.path().join("x.md"), "").unwrap();
    let abs = root.join("README.md");
    let words = format!(
        "see `.shared/state/arc.md`, and (README.md). also {} and {}/x.md and \
         nothere/at.all and ../escape.md and .shared/state/ again .shared/state/arc.md",
        abs.display(),
        outside.path().display()
    );
    assert_eq!(mentioned(root, &[&words]), [
        ".shared/state/arc.md",
        "README.md",
        ".shared/state",
    ]);
    // Words that name no path give none.
    assert!(mentioned(root, &["plain words only"]).is_empty());
}
