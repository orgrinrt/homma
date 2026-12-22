//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The row over commit messages, against real repositories.

use super::*;

fn git(d: &Path, args: &[&str]) -> String {
    let out = git::named(d, args, &[], None).unwrap();
    assert!(out.ok(), "git {args:?}: {}", out.stderr);
    out.stdout.trim().to_string()
}

/// An empty commit of `message`, and its id.
fn commit(d: &Path, message: &str) -> String {
    git(d, &["commit", "-q", "--allow-empty", "-m", message]);
    git(d, &["rev-parse", "HEAD"])
}

fn repo() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    for args in [
        vec!["init", "-q", "-b", "dev"],
        vec!["config", "user.email", "t@t"],
        vec!["config", "user.name", "t"],
        vec!["config", "commit.gpgsign", "false"],
        vec!["config", "tag.gpgsign", "false"],
    ] {
        git(d.path(), &args);
    }
    d
}

fn texts(rows: &str) -> CommitTexts {
    toml::from_str(rows).unwrap()
}

/// Each finding as its severity and message, every one under the one id.
fn found(d: &Path, texts: &CommitTexts, from: Option<&str>) -> Vec<(CheckSeverity, String)> {
    findings(d, "x", texts, from, "dev")
        .unwrap()
        .into_iter()
        .map(|f| {
            assert_eq!(f.id, ID);
            (f.severity, f.message)
        })
        .collect()
}

const BADGER: &str = "[[rows]]\nrefuses = 'badger'\nwhy = \"names the sett\"\n";

#[test]
fn a_message_is_read_from_the_tag_to_the_tip_and_whole_where_there_is_no_tag() {
    // Mutation: the range's start dropped, or the tip's own commit left out.
    let d = repo();
    let old = commit(d.path(), "feat: a badger");
    git(d.path(), &["tag", "v0.1.0"]);
    commit(d.path(), "feat: nothing of note");
    let new = commit(d.path(), "fix: x\n\nseen by a badger");
    let rows = texts(BADGER);
    let line = |sha: &str| {
        (
            CheckSeverity::Error,
            format!("`{}`: names the sett", &sha[.. 8]),
        )
    };
    assert_eq!(found(d.path(), &rows, Some("v0.1.0")), [line(&new)]);
    assert_eq!(found(d.path(), &rows, None), [line(&new), line(&old)]);
}

#[test]
fn a_token_shape_in_a_message_is_found_with_no_row_declared_and_never_quoted() {
    // Mutation: the shape read only where rows are declared, or the message put in the finding.
    let d = repo();
    commit(d.path(), "feat: first");
    assert!(found(d.path(), &CommitTexts::default(), None).is_empty());
    let token = format!("ghp_{}", "a".repeat(36));
    commit(d.path(), &format!("fix: x\n\nran with {token}"));
    let all = found(d.path(), &CommitTexts::default(), None);
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0].0, CheckSeverity::Error);
    assert!(all[0].1.contains("token-shaped") && !all[0].1.contains(&token));
}

#[test]
fn a_subject_row_passes_over_a_merge_and_a_refusing_one_reads_it() {
    // Mutation: a merge's subject held to the shape, or its message never read.
    let d = repo();
    commit(d.path(), "feat: first");
    git(d.path(), &["switch", "-qc", "side"]);
    commit(d.path(), "feat: side");
    git(d.path(), &["switch", "-q", "dev"]);
    git(d.path(), &[
        "merge",
        "-q",
        "--no-ff",
        "-m",
        "Merge side\n\nby a badger",
        "side",
    ]);
    let shape = "[[rows]]\nsubject = '^feat: '\nwhy = \"a type first\"\n";
    assert!(found(d.path(), &texts(shape), None).is_empty());
    assert_eq!(found(d.path(), &texts(BADGER), None).len(), 1);
}

#[test]
fn a_kept_commit_is_a_warning_and_another_commit_of_the_same_text_is_not() {
    // Mutation: the kept list unread, or read by the text and not the id.
    let d = repo();
    let kept = commit(d.path(), "fix: a badger");
    commit(d.path(), "fix: a badger again");
    let all = found(
        d.path(),
        &texts(&format!("kept = [\"{kept}\"]\n{BADGER}")),
        None,
    );
    assert_eq!(all.iter().map(|(s, _)| *s).collect::<Vec<_>>(), [
        CheckSeverity::Error,
        CheckSeverity::Warn
    ]);
    assert!(all[1].1.starts_with(&format!("`{}`", &kept[.. 8])));
}

#[test]
fn a_row_for_another_repository_is_not_asked() {
    // Mutation: a row's `repos` never read by the check.
    let d = repo();
    commit(d.path(), "fix: a badger");
    let rows = |repo: &str| texts(&format!("{BADGER}repos = [\"{repo}\"]\n"));
    assert!(found(d.path(), &rows("y"), None).is_empty());
    assert_eq!(found(d.path(), &rows("x"), None).len(), 1);
}

#[test]
fn a_trunk_that_is_not_there_is_an_error_and_no_clean_answer() {
    // Mutation: git's refusal of the range read as no commit.
    let d = repo();
    commit(d.path(), "feat: first");
    assert!(findings(d.path(), "x", &CommitTexts::default(), None, "gone").is_err());
}

#[test]
fn a_subject_a_row_does_not_fit_is_found_and_the_rest_of_its_message_is_not_asked() {
    // Mutation: the whole message handed over as the subject, whose second line fits.
    let d = repo();
    commit(d.path(), "feat: first");
    let bad = commit(d.path(), "First things\n\nfeat: second");
    let shape = "[[rows]]\nsubject = '(?m)^feat: '\nwhy = \"a type first\"\n";
    assert_eq!(found(d.path(), &texts(shape), None), [(
        CheckSeverity::Error,
        format!("`{}`: a type first", &bad[.. 8])
    )]);
}

#[test]
fn a_signed_commit_is_read_as_any_other_where_the_person_has_signatures_shown() {
    // Mutation: git's words on the signature left in the log, which the id is then read with.
    let d = repo();
    let token = format!("ghp_{}", "a".repeat(36));
    let sha = git::signed_commit(d.path(), &format!("fix: a badger\n\n{token}"));
    git(d.path(), &["config", "log.showSignature", "true"]);
    let short = &sha[.. 8];
    assert_eq!(found(d.path(), &texts(BADGER), None), [
        (
            CheckSeverity::Error,
            format!("`{short}`: the message holds a token-shaped string")
        ),
        (CheckSeverity::Error, format!("`{short}`: names the sett")),
    ]);
    let kept = texts(&format!("kept = [\"{sha}\"]\n{BADGER}"));
    assert!(
        found(d.path(), &kept, None)
            .iter()
            .all(|(s, _)| *s == CheckSeverity::Warn)
    );
}

#[test]
fn a_trunk_with_a_directory_of_its_name_is_read_whole() {
    // Mutation: the range left open, which git refuses to tell from the directory.
    let d = repo();
    std::fs::create_dir(d.path().join("dev")).unwrap();
    std::fs::write(d.path().join("dev/a"), "a\n").unwrap();
    git(d.path(), &["add", "dev"]);
    commit(d.path(), "fix: a badger");
    assert_eq!(found(d.path(), &texts(BADGER), None).len(), 1);
}
