//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What a push of the release takes along, and what is read of one that fails.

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
    for branch in ["main", "main:refs/heads/side"] {
        push(p, "origin", branch, false).unwrap();
    }
    tag_annotated(p, "kept", &head(p).unwrap(), "kept").unwrap();
    git(p, &["config", "push.followTags", "true"]).unwrap();
    (d, far)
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
    std::fs::write(p.join("b"), "b").unwrap();
    let made = commit_paths(p, &["b"], "feat: second").unwrap();
    push(p, "origin", "main", false).unwrap();
    assert_eq!(head(far.path()).unwrap(), made);
    // The control: the remote does refuse a tag that is named, and says so of the ref.
    let said = push(p, "origin", "refs/tags/kept", false).unwrap_err();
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
    // Mutation: the words looked for anywhere on standard output, or in the last column of a line
    // with no regard to its flag, takes a gate of the clone for the remote; or the error stream
    // alone kept, which loses what the gate said.
    let (d, far) = followed();
    let p = d.path();
    let hooks = p.join("hooks");
    std::fs::create_dir(&hooks).unwrap();
    crate::testing::set_hooks_path(p, hooks.to_str().unwrap());
    std::fs::write(p.join("b"), "b").unwrap();
    commit_paths(p, &["b"], "feat: second").unwrap();
    let before = head(far.path()).unwrap();
    for line in [
        " ! [remote rejected] main -> main (as a person sees it)",
        "main\tmain:main\t[remote rejected] (the last run)",
        "[remote rejected]",
    ] {
        homma_fixture::script(
            &hooks.join("pre-push"),
            &format!("#!/bin/sh\ncat <<'end'\n{line}\nend\nexit 1\n"),
            0o755,
        );
        let said = push(p, "origin", "main", false).unwrap_err();
        assert!(
            matches!(&said, GitError::Failed { stderr, .. } if stderr.contains(line)),
            "{said:?}"
        );
    }
    assert_eq!(head(far.path()).unwrap(), before);
}
