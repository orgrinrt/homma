//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a push of the release takes along, where it goes, and what is read of one that fails.

use super::tests::repo;
use super::*;

/// The scratch repository with a bare `origin` beside it that holds `main` and `side`, a tag
/// `kept` of its own on `main`, and settings that have git send such a tag with a push.
fn followed() -> (tempfile::TempDir, tempfile::TempDir) {
    let (d, far) = (repo(), tempfile::tempdir().unwrap());
    let p = d.path();
    git(far.path(), &["init", "--quiet", "--bare", "-b", "main"]).unwrap();
    let to = far.path().to_str().unwrap();
    git(p, &["remote", "add", "origin", to]).unwrap();
    let tip = head(p).unwrap();
    for what in [Pushed::branch("main"), Pushed::at(&tip, "side")] {
        push(p, "origin", &what, false).unwrap();
    }
    tag_annotated(p, "kept", &tip, "kept").unwrap();
    git(p, &["config", "push.followTags", "true"]).unwrap();
    (d, far)
}

/// A commit of `text` in the file `name` of the repository at `p`.
fn written(p: &Path, name: &str, text: &str) -> String {
    std::fs::write(p.join(name), text).unwrap();
    commit_paths(p, &[name], "feat: another").unwrap()
}

#[test]
fn a_push_takes_no_tag_the_settings_add_and_none_of_its_refusals() {
    // Mutation: the push left to the person's settings, which makes a tag of the clone public, and
    // has a remote that refuses the tag read as one that refused the branch it took.
    let (d, far) = followed();
    let p = d.path();
    homma_fixture::script(
        &far.path().join("hooks/update"),
        "#!/bin/sh\ncase \"$1\" in refs/tags/*) exit 1 ;; esac\n",
        0o755,
    );
    let made = written(p, "b", "b");
    push(p, "origin", &Pushed::branch("main"), false).unwrap();
    assert_eq!(head(far.path()).unwrap(), made);
    // The control: the remote does refuse a tag that is named, and says so of the ref.
    let said = push(p, "origin", &Pushed::tag("kept"), false).unwrap_err();
    assert!(matches!(said, GitError::Refused { .. }), "{said}");
}

#[test]
fn a_branch_deleted_takes_no_tag_along() {
    // Mutation: the deletion left to the person's settings, which send the tag with it.
    let (d, far) = followed();
    let p = d.path();
    delete_branch(p, "origin", "side", &head(p).unwrap()).unwrap();
    assert_eq!(
        remote_tags(p, "origin").unwrap(),
        Vec::<(String, String)>::new()
    );
    assert!(sha(far.path(), "refs/heads/side").is_err());
}

#[test]
fn a_hook_that_prints_the_words_of_a_refusal_is_no_refusal_and_is_heard() {
    // Mutation: the words looked for anywhere on standard output, in the last column of a line with
    // no regard to its flag, or in git's own line of whichever ref, takes a gate of the clone for
    // the remote; or the error stream alone kept, which loses what the gate said.
    let (d, far) = followed();
    let p = d.path();
    let hooks = p.join("hooks");
    std::fs::create_dir(&hooks).unwrap();
    crate::testing::set_hooks_path(p, hooks.to_str().unwrap());
    written(p, "b", "b");
    let before = head(far.path()).unwrap();
    for line in [
        " ! [remote rejected] main -> main (as a person sees it)",
        "main\tmain:main\t[remote rejected] (the last run)",
        "[remote rejected]",
        "!\trefs/heads/main:refs/heads/copy\t[remote rejected] (a push of the hook's own)",
    ] {
        homma_fixture::script(
            &hooks.join("pre-push"),
            &format!("#!/bin/sh\ncat <<'end'\n{line}\nend\nexit 1\n"),
            0o755,
        );
        let said = push(p, "origin", &Pushed::branch("main"), false).unwrap_err();
        assert!(
            matches!(&said, GitError::Failed { stderr, .. } if stderr.contains(line)),
            "{said:?}"
        );
    }
    assert_eq!(head(far.path()).unwrap(), before);
}

#[test]
fn a_refusal_is_read_of_a_commit_a_tag_and_a_forced_branch_as_of_a_branch() {
    // Mutation: the refs compared as one kind of push writes them and not as git gives each back.
    let (d, far) = followed();
    let p = d.path();
    homma_fixture::script(
        &far.path().join("hooks/update"),
        "#!/bin/sh\nexit 1\n",
        0o755,
    );
    let made = written(p, "b", "b");
    for (what, force) in [
        (Pushed::branch("main"), false),
        (Pushed::branch("main"), true),
        (Pushed::at(&made, "new"), false),
        (Pushed::tag("kept"), false),
    ] {
        let said = push(p, "origin", &what, force).unwrap_err();
        assert!(matches!(said, GitError::Refused { .. }), "{what:?}: {said}");
    }
}

#[test]
fn a_remote_that_takes_no_single_ref_is_refused_and_nothing_goes_there() {
    // Mutation: a push to two addresses made, where one can take what the other refuses; a mirror
    // left to git; or the deletion left out of either.
    for (key, value, why) in [
        (
            "remote.origin.pushurl",
            "",
            "`origin` has 2 push addresses, and what one of them takes says nothing of the others; \
             leave it one, and give each of the others a remote of its own",
        ),
        ("remote.origin.mirror", "yes", "`origin` is set as a mirror"),
    ] {
        let (d, far) = followed();
        let p = d.path();
        let other = tempfile::tempdir().unwrap();
        git(other.path(), &["init", "--quiet", "--bare", "-b", "main"]).unwrap();
        if value.is_empty() {
            for at in [far.path(), other.path()] {
                git(p, &["config", "--add", key, at.to_str().unwrap()]).unwrap();
            }
        } else {
            git(p, &["config", key, value]).unwrap();
        }
        let tip = head(p).unwrap();
        written(p, "b", "b");
        let pushed = push(p, "origin", &Pushed::branch("main"), false).unwrap_err();
        let deleted = delete_branch(p, "origin", "side", &tip).unwrap_err();
        for said in [pushed, deleted] {
            assert!(said.to_string().contains(why), "{said}");
        }
        assert_eq!(sha(far.path(), "refs/heads/main").unwrap(), tip);
        assert_eq!(sha(far.path(), "refs/heads/side").unwrap(), tip);
        assert!(tags(other.path()).unwrap().is_empty() && head(other.path()).is_err());
    }
}

/// A repository of its own at `sub` of the one at `p`, with a remote of its own that has all but
/// its last commit, which the one at `p` names.
fn with_a_submodule_behind(p: &Path) -> tempfile::TempDir {
    let far = tempfile::tempdir().unwrap();
    git(far.path(), &["init", "--quiet", "--bare", "-b", "main"]).unwrap();
    let sub = p.join("sub");
    std::fs::create_dir(&sub).unwrap();
    for args in [
        vec!["init", "--quiet", "-b", "main"],
        vec!["config", "user.email", "t@t"],
        vec!["config", "user.name", "t"],
        vec!["config", "commit.gpgsign", "false"],
        vec!["remote", "add", "origin", far.path().to_str().unwrap()],
        vec!["commit", "--quiet", "--allow-empty", "-m", "feat: first"],
        vec!["push", "--quiet", "origin", "main"],
        vec!["commit", "--quiet", "--allow-empty", "-m", "feat: unsaid"],
    ] {
        git(&sub, &args).unwrap();
    }
    let modules = "[submodule \"sub\"]\n\tpath = sub\n\turl = ../sub\n";
    std::fs::write(p.join(".gitmodules"), modules).unwrap();
    commit_paths(p, &["sub", ".gitmodules"], "feat: name it").unwrap();
    far
}

#[test]
fn a_push_never_pushes_a_submodule_and_checks_one_where_the_settings_look_at_it() {
    // Mutation: the push left to the settings, which makes another repository's commits public, or,
    // at `only`, pushes those alone and says the branch went; the check taken from a person who has
    // it; or one made where nobody asked.
    let on = [
        ("push.recurseSubmodules", "on-demand"),
        ("push.recurseSubmodules", "only"),
        ("push.recurseSubmodules", "check"),
        ("submodule.recurse", "true"),
    ];
    let off = [("push.recurseSubmodules", "no"), ("submodule.recurse", "false")];
    let all = on
        .iter()
        .map(|s| (s, true))
        .chain(off.iter().map(|s| (s, false)));
    for ((key, value), looks) in all {
        let (d, far) = followed();
        let p = d.path();
        let theirs = with_a_submodule_behind(p);
        let was = head(theirs.path()).unwrap();
        git(p, &["config", key, value]).unwrap();
        let went = push(p, "origin", &Pushed::branch("main"), false);
        assert_eq!(head(theirs.path()).unwrap(), was, "{key} {value}");
        if looks {
            let said = went.unwrap_err().to_string();
            assert!(said.contains("sub"), "{key} {value}: {said}");
            assert_ne!(head(far.path()).unwrap(), head(p).unwrap());
            git(&p.join("sub"), &["push", "--quiet", "origin", "main"]).unwrap();
            push(p, "origin", &Pushed::branch("main"), false).unwrap();
        } else {
            went.unwrap();
        }
        assert_eq!(head(far.path()).unwrap(), head(p).unwrap(), "{key} {value}");
    }
}

#[test]
fn the_setting_of_submodules_git_reads_last_is_the_one_a_push_goes_by() {
    // Mutation: either of the two taken wherever it is there, by which a push checks where the
    // person's own would not, or does not where theirs would; one with no value read as off, or an
    // empty one as on.
    let each = |push: &str, recurse: &str| {
        let push = format!("[push]\n\trecurseSubmodules{push}\n");
        let recurse = format!("[submodule]\n\trecurse{recurse}\n");
        [format!("{recurse}{push}"), format!("{push}{recurse}")]
    };
    let mut cases = Vec::new();
    for (push, recurse, looks) in [
        (" = check", " = false", [true, false]),
        (" = no", " = true", [false, true]),
        (" = no", "", [false, true]),
        (" = check", " =", [true, false]),
        (" = Off", " = yes", [false, true]),
    ] {
        cases.extend(each(push, recurse).into_iter().zip(looks));
    }
    for (settings, looks) in cases {
        let (d, far) = followed();
        let p = d.path();
        let theirs = with_a_submodule_behind(p);
        let was = head(theirs.path()).unwrap();
        let at = p.join(".git/config");
        let own = std::fs::read_to_string(&at).unwrap();
        std::fs::write(at, format!("{own}{settings}")).unwrap();
        let went = push(p, "origin", &Pushed::branch("main"), false);
        assert_eq!(went.is_err(), looks, "{settings}: {went:?}");
        assert_eq!(head(theirs.path()).unwrap(), was, "{settings}");
        let there = head(far.path()).unwrap();
        assert_eq!(there != head(p).unwrap(), looks, "{settings}");
    }
}

#[test]
fn a_submodule_is_checked_by_what_its_clone_knows_of_its_remotes() {
    // It holds what the design says of the check, which is git's own: a git that asks the remote, or
    // that refuses a submodule whose clone knows no branch of one, is seen here. Mutation: the check
    // left out passes the first.
    let (d, _far) = followed();
    let p = d.path();
    let theirs = with_a_submodule_behind(p);
    git(p, &["config", "push.recurseSubmodules", "on-demand"]).unwrap();
    let sub = p.join("sub");
    let to = theirs.path().to_str().unwrap();
    // the commit is there, sent by its address, which moves no branch the clone knows of its remote
    git(&sub, &["push", "--quiet", to, "main:refs/heads/sent"]).unwrap();
    let said = push(p, "origin", &Pushed::branch("main"), false).unwrap_err();
    assert!(said.to_string().contains("sub"), "{said}");
    git(&sub, &["fetch", "--quiet", "origin"]).unwrap();
    push(p, "origin", &Pushed::branch("main"), false).unwrap();
    git(&sub, &["remote", "remove", "origin"]).unwrap();
    git(&sub, &[
        "commit",
        "--quiet",
        "--allow-empty",
        "-m",
        "feat: alone",
    ])
    .unwrap();
    commit_paths(p, &["sub"], "feat: name that").unwrap();
    push(p, "origin", &Pushed::branch("main"), false).unwrap();
}

#[test]
fn a_deletion_the_remote_refuses_is_a_refusal() {
    // Mutation: the deletion's own failure given as any, or its line looked for with a commit in it.
    let (d, far) = followed();
    let p = d.path();
    homma_fixture::script(
        &far.path().join("hooks/update"),
        "#!/bin/sh\nexit 1\n",
        0o755,
    );
    let said = delete_branch(p, "origin", "side", &head(p).unwrap()).unwrap_err();
    assert!(matches!(said, GitError::Refused { .. }), "{said}");
}
