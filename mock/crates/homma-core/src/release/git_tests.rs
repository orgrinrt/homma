//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The git wrappers against real temporary repositories, so every answer is
//! git's own rather than a parsed guess about it.

use super::*;

#[test]
fn the_subjects_are_the_commits_own_where_the_person_has_signatures_shown() {
    // Mutation: a `log` started as the person's settings have it, whose words on the signature are
    // read as a commit of their own.
    let d = repo();
    let id = crate::testing::signed_commit(d.path(), "feat: signed");
    let read = subjects_to(d.path(), "main").unwrap();
    assert_eq!(read[0].subject, "feat: signed");
    assert!(id.starts_with(&read[0].sha), "{read:?}");
    // The control: git asked plainly does write them, so the setting is one that shows.
    let plain = sh::run(d.path(), "git", &["log", "-1", "--format=%s"]).unwrap();
    assert_ne!(plain.stdout.trim(), "feat: signed");
}

#[test]
fn the_subjects_of_a_branch_with_a_directory_of_its_name_are_read() {
    // Mutation: the range left open, which git refuses to tell from the directory.
    let d = repo();
    std::fs::create_dir(d.path().join("main")).unwrap();
    std::fs::write(d.path().join("main/a"), "a").unwrap();
    commit_paths(d.path(), &["main/a"], "feat: a directory").unwrap();
    assert_eq!(
        subjects_to(d.path(), "main").unwrap()[0].subject,
        "feat: a directory"
    );
}

pub(super) fn repo() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    for args in [
        vec!["init", "--quiet", "-b", "main"],
        vec!["config", "user.email", "t@t"],
        vec!["config", "user.name", "t"],
        vec!["config", "commit.gpgsign", "false"],
        vec!["config", "tag.gpgsign", "false"],
    ] {
        git(p, &args).unwrap();
    }
    std::fs::write(p.join("a"), "a").unwrap();
    commit_paths(p, &["a"], "feat: first").unwrap();
    d
}

#[test]
fn a_clean_tree_is_clean_and_an_untracked_file_dirties_it() {
    let d = repo();
    assert!(is_clean(d.path()).unwrap());
    std::fs::write(d.path().join("b"), "b").unwrap();
    assert!(!is_clean(d.path()).unwrap());
}

#[test]
fn the_branch_is_read_and_a_detached_head_is_none() {
    let d = repo();
    assert_eq!(current_branch(d.path()).unwrap().as_deref(), Some("main"));
    let h = head(d.path()).unwrap();
    git(d.path(), &["checkout", "--quiet", &h]).unwrap();
    assert_eq!(current_branch(d.path()).unwrap(), None);
}

#[test]
fn an_annotated_tag_is_told_from_a_lightweight_one_and_points_at_its_commit() {
    let d = repo();
    let h = head(d.path()).unwrap();
    tag_annotated(d.path(), "v0.1.0", &h, "v0.1.0").unwrap();
    git(d.path(), &["tag", "light", &h]).unwrap();
    assert!(tag_is_annotated(d.path(), "v0.1.0").unwrap());
    assert!(!tag_is_annotated(d.path(), "light").unwrap());
    assert_eq!(tag_target(d.path(), "v0.1.0").unwrap(), h);
    let mut t = tags(d.path()).unwrap();
    t.sort();
    assert_eq!(t, vec!["light".to_string(), "v0.1.0".to_string()]);
    assert!(matches!(sha(d.path(), "nope"), Err(GitError::Missing(_))));
}

#[test]
fn a_tag_reads_as_its_message_whether_or_not_it_carries_a_signature_block() {
    // Mutation: a message read whole, signature included, fails every signed case.
    let d = repo();
    let h = head(d.path()).unwrap();
    tag_annotated(d.path(), "plain", &h, "v1\n\nrev = \"a\"").unwrap();
    assert_eq!(
        tag_message(d.path(), "refs/tags/plain").unwrap(),
        "v1\n\nrev = \"a\""
    );
    // a tag object written with a block after its message, as git signs one, and no key to sign
    for (message, block) in [
        ("v1\n\nrev = \"a\"\n", "PGP SIGNATURE"),
        ("v1\n\nrev = \"a\"\n", "SSH SIGNATURE"),
        ("v1\n\nrev = \"a\"\n", "SIGNED MESSAGE"),
        ("v1\n", "PGP SIGNATURE"),
    ] {
        let object = format!(
            "object {h}\ntype commit\ntag signed\ntagger t <t@t> 0 +0000\n\n{message}-----BEGIN \
             {block}-----\n\nabc\n-----END {block}-----\n"
        );
        let made = named(
            d.path(),
            &["hash-object", "-t", "tag", "-w", "--stdin"],
            &[],
            Some(&object),
        )
        .unwrap();
        git(d.path(), &[
            "update-ref",
            "refs/tags/signed",
            made.stdout.trim(),
        ])
        .unwrap();
        assert!(tag_is_annotated(d.path(), "refs/tags/signed").unwrap());
        assert_eq!(
            tag_message(d.path(), "refs/tags/signed").unwrap(),
            message.trim_end(),
            "{block}"
        );
    }
}

#[test]
fn subjects_come_newest_first_with_the_pr_number_where_a_merge_carries_one() {
    let d = repo();
    let base = head(d.path()).unwrap();
    std::fs::write(d.path().join("b"), "b").unwrap();
    commit_paths(d.path(), &["b"], "fix: second").unwrap();
    std::fs::write(d.path().join("c"), "c").unwrap();
    commit_paths(d.path(), &["c"], "Merge pull request #7 from x/y").unwrap();
    std::fs::write(d.path().join("d"), "d").unwrap();
    commit_paths(d.path(), &["d"], "docs: rewrite readme (#9)").unwrap();
    let s = subjects(d.path(), &base, "HEAD").unwrap();
    let got: Vec<(&str, Option<u64>)> = s.iter().map(|x| (x.subject.as_str(), x.pr)).collect();
    assert_eq!(got, vec![
        ("docs: rewrite readme (#9)", Some(9)),
        ("Merge pull request #7 from x/y", Some(7)),
        ("fix: second", None),
    ]);
    assert_eq!(pr_number("fix: issue #12 in parser"), None);
}

#[test]
fn a_no_ff_merge_makes_a_two_parent_commit_and_a_tag_lands_on_it() {
    let d = repo();
    let p = d.path();
    git(p, &["switch", "--quiet", "-c", "dev"]).unwrap();
    std::fs::write(p.join("b"), "b").unwrap();
    commit_paths(p, &["b"], "feat: on dev").unwrap();
    switch(p, "main").unwrap();
    let merge = merge_no_ff(p, "dev", "release: 0.1.0").unwrap();
    assert_eq!(parent_count(p, &merge).unwrap(), 2);
    assert!(is_ancestor(p, "dev", "main").unwrap());
    assert!(!is_ancestor(p, "main", "dev").unwrap());
    tag_annotated(p, "v0.1.0", &merge, "v0.1.0").unwrap();
    assert_eq!(tag_target(p, "v0.1.0").unwrap(), merge);
}

#[test]
fn first_parent_touching_lists_the_merge_that_brought_a_change_and_not_the_side() {
    let d = repo();
    let p = d.path();
    std::fs::write(p.join("Cargo.toml"), "v = 1\n").unwrap();
    commit_paths(p, &["Cargo.toml"], "chore: manifest").unwrap();
    let on_main = head(p).unwrap();
    git(p, &["switch", "--quiet", "-c", "dev"]).unwrap();
    std::fs::write(p.join("Cargo.toml"), "v = 2\n").unwrap();
    commit_paths(p, &["Cargo.toml"], "chore: bump").unwrap();
    let on_dev = head(p).unwrap();
    switch(p, "main").unwrap();
    let merge = merge_no_ff(p, "dev", "release").unwrap();
    std::fs::write(p.join("other"), "o").unwrap();
    commit_paths(p, &["other"], "docs: unrelated").unwrap();
    let got = first_parent_touching(p, "main", "Cargo.toml").unwrap();
    assert_eq!(got, vec![merge.clone(), on_main.clone()]);
    assert!(!got.contains(&on_dev), "the side commit is not on the walk");
    assert!(first_parent_touching(p, "main", "nope").unwrap().is_empty());
}

#[test]
fn an_orphan_branch_holds_only_its_files_and_has_no_parent() {
    let d = repo();
    let p = d.path();
    let c = write_orphan_branch(
        p,
        "badges",
        &[("tests.json", "{\"a\":1}"), ("gate.json", "{}")],
        "badges",
    )
    .unwrap();
    assert_eq!(parent_count(p, &c).unwrap(), 0);
    let mut files = files_on(p, "badges").unwrap();
    files.sort();
    assert_eq!(files, vec![
        ("gate.json".to_string(), "{}".to_string()),
        ("tests.json".to_string(), "{\"a\":1}".to_string()),
    ]);
    assert!(is_clean(p).unwrap());
    assert_eq!(current_branch(p).unwrap().as_deref(), Some("main"));
    let again = write_orphan_branch(p, "badges", &[("gate.json", "x")], "badges").unwrap();
    assert_eq!(files_on(p, "badges").unwrap(), vec![(
        "gate.json".to_string(),
        "x".to_string()
    )]);
    assert_eq!(parent_count(p, &again).unwrap(), 0);
}

#[test]
fn commit_paths_leaves_other_staged_files_alone() {
    let d = repo();
    let p = d.path();
    std::fs::write(p.join("mine"), "m").unwrap();
    std::fs::write(p.join("theirs"), "t").unwrap();
    git(p, &["add", "theirs"]).unwrap();
    commit_paths(p, &["mine"], "chore: mine").unwrap();
    let status = trimmed(p, &["status", "--porcelain"]).unwrap();
    assert_eq!(status, "A  theirs");
}

#[test]
fn modified_and_untracked_are_told_apart_and_tracked_at_reads_a_rev() {
    let d = repo();
    let p = d.path();
    assert!(modified(p).unwrap().is_empty());
    assert!(untracked(p).unwrap().is_empty());
    std::fs::write(p.join("a"), "changed").unwrap();
    std::fs::create_dir(p.join("d")).unwrap();
    std::fs::write(p.join("d/new"), "n").unwrap();
    assert_eq!(modified(p).unwrap(), vec!["a"]);
    assert_eq!(untracked(p).unwrap(), vec!["d/new"]);
    assert_eq!(tracked_at(p, "HEAD").unwrap(), vec!["a"]);
    assert_eq!(show(p, "HEAD", "a").unwrap().as_deref(), Some("a"));
    assert_eq!(show(p, "HEAD", "d/new").unwrap(), None);
}

#[test]
fn a_remote_answers_its_tags_peeled_and_a_branch_is_pushed_only_once_it_is_there() {
    let d = repo();
    let p = d.path();
    let bare = tempfile::tempdir().unwrap();
    git(bare.path(), &["init", "--quiet", "--bare"]).unwrap();
    git(p, &[
        "remote",
        "add",
        "origin",
        bare.path().to_str().unwrap(),
    ])
    .unwrap();
    assert!(!is_pushed(p, "origin", "main").unwrap());
    push(p, "origin", &Pushed::branch("main"), false).unwrap();
    assert!(is_pushed(p, "origin", "main").unwrap());
    let h = head(p).unwrap();
    tag_annotated(p, "v0.1.0", &h, "v0.1.0").unwrap();
    git(p, &["tag", "light", &h]).unwrap();
    assert!(remote_tags(p, "origin").unwrap().is_empty());
    push(p, "origin", &Pushed::tag("v0.1.0"), false).unwrap();
    push(p, "origin", &Pushed::tag("light"), false).unwrap();
    let tags = remote_tags(p, "origin").unwrap();
    assert_eq!(tags, vec![
        ("light".to_string(), h.clone()),
        ("v0.1.0".to_string(), h.clone())
    ]);
    std::fs::write(p.join("b"), "b").unwrap();
    commit_paths(p, &["b"], "feat: b").unwrap();
    assert!(
        !is_pushed(p, "origin", "main").unwrap(),
        "a new commit is unpushed"
    );
    fetch(p, "origin").unwrap();
    assert!(!is_pushed(p, "origin", "main").unwrap());
}

#[test]
fn a_status_path_with_a_space_or_a_byte_outside_ascii_reads_as_named() {
    // Mutation: the porcelain read unseparated, which quotes these names.
    let d = repo();
    let p = d.path();
    std::fs::write(p.join("a b"), "x").unwrap();
    std::fs::write(p.join("ä"), "x").unwrap();
    git(p, &["add", "a b", "ä"]).unwrap();
    git(p, &["commit", "--quiet", "-m", "chore: odd names"]).unwrap();
    std::fs::write(p.join("a b"), "y").unwrap();
    std::fs::write(p.join("ä"), "y").unwrap();
    std::fs::write(p.join("new c"), "n").unwrap();
    assert_eq!(modified(p).unwrap(), vec!["a b", "ä"]);
    assert_eq!(untracked(p).unwrap(), vec!["new c"]);
    git(p, &["mv", "a b", "moved d"]).unwrap();
    let mut m = modified(p).unwrap();
    m.sort();
    assert_eq!(m, vec!["moved d", "ä"]);
}

#[test]
fn a_rename_in_either_column_names_where_it_came_from() {
    let d = repo();
    let p = d.path();
    std::fs::write(p.join("b"), "a fair amount of text, so a rename is found\n").unwrap();
    commit_paths(p, &["b"], "feat: second").unwrap();
    // In the index.
    git(p, &["mv", "a", "a2"]).unwrap();
    // In the working tree only: moved by hand and its new name intended.
    std::fs::rename(p.join("b"), p.join("b2")).unwrap();
    git(p, &["add", "--intent-to-add", "b2"]).unwrap();
    let entries = status_entries(p, &[]).unwrap();
    let staged = entries
        .iter()
        .find(|e| e.path == "a2")
        .unwrap_or_else(|| panic!("{entries:?}"));
    assert_eq!(
        (staged.xy.as_str(), staged.from.as_deref()),
        ("R ", Some("a"))
    );
    let moved = entries
        .iter()
        .find(|e| e.path == "b2")
        .unwrap_or_else(|| panic!("{entries:?}"));
    assert_eq!(
        (moved.xy.as_str(), moved.from.as_deref()),
        (" R", Some("b"))
    );
    // Neither source is read as an entry of its own.
    assert!(
        !entries.iter().any(|e| e.path == "a" || e.path == "b"),
        "{entries:?}"
    );
}

#[test]
fn the_common_dir_of_a_worktree_is_its_clone_s_and_tracked_reads_the_index() {
    let d = repo();
    let p = d.path();
    let wt = p.join("wt");
    git(p, &["worktree", "add", "--quiet", "--detach", "wt"]).unwrap();
    assert_eq!(
        common_dir(&wt).unwrap().canonicalize().unwrap(),
        p.join(".git").canonicalize().unwrap()
    );
    std::fs::write(p.join("loose"), "x").unwrap();
    std::fs::write(p.join("added"), "x").unwrap();
    git(p, &["add", "added"]).unwrap();
    assert_eq!(tracked(p, &["a", "added", "loose", "absent"]).unwrap(), [
        "a", "added"
    ]);
}

/// What the reads that name their repository by its directory give for
/// `ours`: its status, its common directory, its head, a file at its head and
/// the paths its index tracks.
fn read_by_directory(
    ours: &Path,
) -> (
    Vec<StatusEntry>,
    std::path::PathBuf,
    String,
    Option<String>,
    Vec<String>,
) {
    (
        status_entries(ours, &[]).unwrap(),
        common_dir(ours).unwrap(),
        head(ours).unwrap(),
        show(ours, "HEAD", "b").unwrap(),
        tracked(ours, &["a", "b", "c"]).unwrap(),
    )
}

#[test]
fn a_read_naming_its_repository_by_its_directory_gives_the_same_with_another_s_variables_set() {
    let Some(own) = homma_fixture::own_process() else {
        return;
    };
    let ours = repo();
    let other = repo();
    let o = other.path();
    std::fs::write(o.join("b"), "b").unwrap();
    commit_paths(o, &["b"], "feat: second").unwrap();
    std::fs::write(o.join("c"), "c").unwrap();
    git(o, &["add", "c"]).unwrap();
    let unset = read_by_directory(ours.path());
    let other_git = o.join(".git");
    // The variables git hands a hook of the other repository, the index a
    // commit there is made from among them.
    // SAFETY: this test's own process, and the test has started no thread.
    unsafe {
        own.set_var("GIT_DIR", &other_git);
        own.set_var("GIT_WORK_TREE", o);
        own.set_var("GIT_INDEX_FILE", other_git.join("index"));
    }
    assert_eq!(read_by_directory(ours.path()), unset);
    // The control: a git started with the variables reaches the other
    // repository, so the reads above are not equal by chance.
    let reached = sh::run(ours.path(), "git", &["rev-parse", "HEAD"]).unwrap();
    assert_eq!(reached.stdout.trim(), sha(o, "HEAD").unwrap());
    assert_ne!(reached.stdout.trim(), unset.2);
}

#[test]
fn a_tags_object_is_the_remotes_answer_and_no_other_fetchs() {
    // Mutation: the object read from `FETCH_HEAD`, which every fetch of the clone writes over, is
    // whatever another session fetched last.
    let d = repo();
    let far = tempfile::tempdir().unwrap();
    let to = far.path().to_str().unwrap();
    let h = head(d.path()).unwrap();
    tag_annotated(d.path(), "v1", &h, "v1").unwrap();
    git(far.path(), &["init", "--quiet", "--bare"]).unwrap();
    git(d.path(), &["remote", "add", "far", to]).unwrap();
    git(d.path(), &[
        "push",
        "--quiet",
        "far",
        "refs/tags/v1",
        "HEAD:refs/heads/v1",
    ])
    .unwrap();
    // a tag whose name ends as the one asked for does, listed before it
    git(d.path(), &[
        "push",
        "--quiet",
        "far",
        "HEAD:refs/tags/a/refs/tags/v1",
    ])
    .unwrap();
    let object = trimmed(d.path(), &["rev-parse", "refs/tags/v1"]).unwrap();
    git(d.path(), &["tag", "-d", "v1"]).unwrap();
    let theirs = d.path().join(".git/FETCH_HEAD");
    std::fs::write(&theirs, "another session's\n").unwrap();
    assert_eq!(fetch_tag_object(d.path(), "far", "v1").unwrap(), object);
    assert_eq!(
        std::fs::read_to_string(&theirs).unwrap(),
        "another session's\n"
    );
    assert!(tags(d.path()).unwrap().is_empty(), "no tag is written");
    assert!(matches!(
        fetch_tag_object(d.path(), "far", "v2"),
        Err(GitError::Missing(what)) if what.contains("v2")
    ));
}

#[test]
fn a_tag_moved_between_the_answer_and_the_fetch_is_not_the_one_asked_for() {
    // Mutation: whatever the fetch brought taken for what the remote answered.
    let far = tempfile::tempdir().unwrap();
    let to = far.path().join("far.git");
    let to = to.to_str().unwrap();
    let from = repo();
    let h = head(from.path()).unwrap();
    tag_annotated(from.path(), "v1", &h, "v1").unwrap();
    git(far.path(), &["init", "--quiet", "--bare", "far.git"]).unwrap();
    git(from.path(), &[
        "push",
        "--quiet",
        to,
        "refs/tags/v1",
        "HEAD:refs/heads/main",
    ])
    .unwrap();
    let object = trimmed(from.path(), &["rev-parse", "refs/tags/v1"]).unwrap();
    // the second ask of the remote finds the tag at the commit itself
    let script = far.path().join("upload");
    std::fs::write(
        &script,
        "asked=\"$0.asked\"\n[ -e \"$asked\" ] && git -C \"$1\" update-ref refs/tags/v1 main\n: > \"$asked\"\nexec git-upload-pack \"$1\"\n",
    )
    .unwrap();
    let d = repo();
    git(d.path(), &["remote", "add", "far", to]).unwrap();
    let upload = format!("sh {}", script.display());
    git(d.path(), &["config", "remote.far.uploadpack", &upload]).unwrap();
    let said = fetch_tag_object(d.path(), "far", "v1").unwrap_err();
    assert!(
        matches!(&said, GitError::Missing(what) if what.contains(&object) && what.contains("v1")),
        "{said}"
    );
}

#[test]
fn a_fetched_branch_is_read_by_its_whole_name() {
    // Mutation: the short name, which git takes for a branch or a tag of the clone first.
    let d = repo();
    let far = tempfile::tempdir().unwrap();
    let to = far.path().to_str().unwrap();
    git(far.path(), &["init", "--quiet", "--bare"]).unwrap();
    git(d.path(), &["remote", "add", "far", to]).unwrap();
    git(d.path(), &[
        "push",
        "--quiet",
        "far",
        "HEAD:refs/heads/main",
    ])
    .unwrap();
    let theirs = head(d.path()).unwrap();
    std::fs::write(d.path().join("a"), "b").unwrap();
    commit_paths(d.path(), &["a"], "feat: second").unwrap();
    git(d.path(), &["branch", "far/main"]).unwrap();
    assert_eq!(fetch_branch(d.path(), "far", "main").unwrap(), theirs);
}
