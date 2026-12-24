//! The run that finishes a release its tag began, over the remote a release that stopped leaves
//! behind: a tag whose rows have no `url`, a forge release that is there or not, a file missing
//! from it with its copy kept and not, a rebuild whose digest is the tag's and is not, and a
//! package no registry serves. The tag and the release line are never moved.

use std::cell::Cell;

use super::attach::two;
use super::*;
use crate::release::publish::Served;
use crate::release::registry::Unreachable;
use crate::release::resume::{self, Finish, Finished};

const ENG: &str = "eng-v0.1.1-x86_64-test";
const ENG2: &str = "eng2-v0.1.1-x86_64-test";

/// A forge whose way to it cannot ask what a release holds, as the workspace's route is.
struct Blind<'a>(ByClient<'a>);

impl ReleaseForge for Blind<'_> {
    fn tag(&self, root: &Path, tag: &str, sha: &str, message: &str) -> Result<(), ReleaseError> {
        self.0.tag(root, tag, sha, message)
    }

    fn release(
        &self,
        root: &Path,
        tag: &str,
        version: &Version,
        body: &str,
    ) -> Result<(), ReleaseError> {
        self.0.release(root, tag, version, body)
    }

    fn land(
        &self,
        root: &Path,
        head: &str,
        base: &str,
        title: &str,
        sha: &str,
    ) -> Result<(), ReleaseError> {
        self.0.land(root, head, base, title, sha)
    }

    fn drop_branch(&self, root: &Path, branch: &str, head: &str) -> Result<(), ReleaseError> {
        self.0.drop_branch(root, branch, head)
    }

    fn attach(&self, root: &Path, tag: &str, file: &Path) -> Result<(), ReleaseError> {
        self.0.attach(root, tag, file)
    }
}

/// A release whose run stopped at the attach: the tag with its rows is on the remote, the forge
/// release is made and holds no file, and the copies are kept. The gate run is the one the run
/// measured.
fn stopped_at_the_attach() -> (Run, GateRun) {
    let mut r = two();
    r.attach = true;
    let gate = green_run(&r.f.git(&["rev-parse", "dev"]));
    r.forge.attach_fails.set(true);
    r.release().unwrap_err();
    r.forge.attach_fails.set(false);
    r.forge.events.borrow_mut().clear();
    r.runner.0.borrow_mut().clear();
    *r.forge.holds.borrow_mut() = Some(Vec::new());
    (r, gate)
}

/// A finishing run of `version` over `r`, asking the registry `served`.
fn finish_of(
    r: &Run,
    version: &Version,
    gate: Option<&GateRun>,
    served: Served<'_>,
    dry_run: bool,
) -> Result<Finish, ReleaseError> {
    let p = published();
    let w = client(&r.forge);
    let mut s = setup(&r.runner, &w, &p, "dev");
    s.builder = &r.calls;
    s.cache = r.cache.path();
    s.attach = r.attach;
    s.profile = profile(r.base_url);
    s.served = served;
    resume::finish(&s, r.f.root(), version, gate, dry_run)
}

fn v011() -> Version {
    Version::new(0, 1, 1)
}

/// What a run that finished the release came to, which is not a dry run's plan.
fn done(run: Result<Finish, ReleaseError>) -> Finished {
    match run.unwrap() {
        Finish::Done(finished) => *finished,
        Finish::Planned(plan) => panic!("a dry run came back, not a finished release: {plan}"),
    }
}

/// The run finishing `v0.1.1`, the registry serving what it is asked of.
fn finish(r: &Run, gate: &GateRun) -> Finished {
    done(finish_of(
        r,
        &v011(),
        Some(gate),
        &|_, _, _| Ok(true),
        false,
    ))
}

fn publishes(r: &Run) -> usize {
    r.runner
        .0
        .borrow()
        .iter()
        .filter(|l| l.contains("publish"))
        .count()
}

#[test]
fn a_resumed_run_over_a_tag_whose_rows_have_no_url_attaches_nothing_and_finishes_the_release() {
    // Mutation: a reader that refuses or drops a row with no `url`, a run attaching where the
    // workspace does not, a forge release not made, or a publish or the badges left out fails here.
    let r = two();
    let gate = green_run(&r.f.git(&["rev-parse", "dev"]));
    let released = r.release().unwrap();
    assert!(released.rows.iter().all(|row| row.url().is_none()));
    r.forge.events.borrow_mut().clear();
    r.runner.0.borrow_mut().clear();
    let calls = Cell::new(0);
    let served = |_: Registry, _: &str, _: &Version| -> Result<bool, Unreachable> {
        calls.set(calls.get() + 1);
        Ok(calls.get() > 1)
    };
    let finished = done(finish_of(&r, &v011(), Some(&gate), &served, false));
    assert_eq!(
        finished.rows, released.rows,
        "the rows of the tag, none with a url"
    );
    assert_eq!(finished.rows.len(), 2);
    assert!(finished.made_release);
    assert!(finished.attached.is_empty() && finished.left_off.is_empty());
    assert!(r.forge.attached.borrow().is_empty(), "nothing attached");
    assert_eq!(*r.forge.events.borrow(), ["release v0.1.1"]);
    assert_eq!(publishes(&r), 1, "the package nobody serves is published");
    assert_eq!(
        r.f.git(&["rev-parse", "--verify", "badges"]),
        finished.badges_sha,
        "the badges are written"
    );
    for f in &released.built {
        assert!(f.kept.is_file(), "a file not attached stays kept");
    }
}

/// The tag `tag` made again as git signs one: its object with a signature block after the message,
/// written whole with no key, in the clone and on the remote.
fn signed(f: &Fixture, tag: &str) {
    rewritten(f, tag, |object| {
        format!(
            "{object}\n-----BEGIN PGP SIGNATURE-----\n\niQEzBAABCAAdFiEE\n-----END PGP SIGNATURE-----\n"
        )
    });
}

/// The tag `tag` made again as `edit` makes its object out of the object it is, written whole in
/// the clone and on the remote.
fn rewritten(f: &Fixture, tag: &str, edit: impl FnOnce(String) -> String) {
    let object = edit(f.git(&["cat-file", "tag", tag]));
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("object");
    std::fs::write(&file, object).unwrap();
    for at in [f.root(), f.origin()] {
        let made = crate::testing::git_at(at, &[
            "hash-object",
            "-t",
            "tag",
            "-w",
            file.to_str().unwrap(),
        ])
        .unwrap();
        assert!(made.ok(), "{}", made.log());
        let moved = crate::testing::git_at(at, &[
            "update-ref",
            &format!("refs/tags/{tag}"),
            made.stdout.trim(),
        ])
        .unwrap();
        assert!(moved.ok(), "{}", moved.log());
    }
}

#[test]
fn a_resumed_run_reads_the_rows_of_a_signed_tag_as_those_of_the_tag_it_was_made_as() {
    // Mutation: a message read with its signature block, which is no table, refuses the tag.
    let r = two();
    let gate = green_run(&r.f.git(&["rev-parse", "dev"]));
    let released = r.release().unwrap();
    signed(&r.f, "v0.1.1");
    assert!(
        r.f.git(&["cat-file", "tag", "v0.1.1"])
            .contains("BEGIN PGP SIGNATURE")
    );
    r.forge.events.borrow_mut().clear();
    r.runner.0.borrow_mut().clear();
    let finished = finish(&r, &gate);
    assert_eq!(finished.rows, released.rows);
    assert_eq!(finished.rows.len(), 2);
}

#[test]
fn a_tag_whose_rows_are_refused_is_held_in_the_clone_first_and_the_forge_is_asked_nothing() {
    // Mutation: the rows read before the tag is held, which reads them from a ref the clone does
    // not have yet and refuses with git's words, fails the kind of the refusal; a forge release,
    // an attach or a publish made before the rows are read fails the calls.
    let r = two();
    let gate = green_run(&r.f.git(&["rev-parse", "dev"]));
    r.release().unwrap();
    rewritten(&r.f, "v0.1.1", |object| {
        object.replacen("sha256 = ", "digest = ", 1)
    });
    r.f.git(&["tag", "-d", "v0.1.1"]);
    assert!(r.f.git(&["tag", "--list", "v0.1.1"]).is_empty());
    r.forge.events.borrow_mut().clear();
    r.runner.0.borrow_mut().clear();
    let err = finish_of(&r, &v011(), Some(&gate), &|_, _, _| Ok(true), false).unwrap_err();
    match &err {
        ReleaseError::TagRows {
            tag,
            why,
        } => {
            assert_eq!(tag, "v0.1.1");
            assert!(!why.is_empty(), "{err}");
        },
        other => panic!("{other}"),
    }
    assert_eq!(
        r.f.git(&["tag", "--list", "v0.1.1"]),
        "v0.1.1",
        "the tag is held in the clone before its rows are read"
    );
    assert!(r.forge.events.borrow().is_empty(), "the forge was asked");
    assert_eq!(publishes(&r), 0);
}

#[test]
fn a_forge_release_that_is_there_is_not_made_again_and_one_that_is_not_is_made() {
    // Mutation: a release asked of the forge whether it holds one or not fails the first half; a
    // release never made fails the second.
    let (r, gate) = stopped_at_the_attach();
    let finished = finish(&r, &gate);
    assert!(!finished.made_release);
    assert!(
        !r.forge
            .events
            .borrow()
            .iter()
            .any(|e| e.starts_with("release")),
        "{:?}",
        r.forge.events.borrow()
    );
    *r.forge.holds.borrow_mut() = None;
    let finished = finish(&r, &gate);
    assert!(finished.made_release);
    assert!(
        r.forge
            .events
            .borrow()
            .contains(&"release v0.1.1".to_string())
    );
}

#[test]
fn a_way_to_the_forge_that_cannot_ask_makes_the_release_and_attaches_each_file() {
    // Mutation: a release taken as there where the forge was not asked fails here.
    let (r, gate) = stopped_at_the_attach();
    let p = published();
    let w = Blind(client(&r.forge));
    let mut s = setup(&r.runner, &w, &p, "dev");
    s.builder = &r.calls;
    s.cache = r.cache.path();
    s.attach = true;
    let finished = done(resume::finish(&s, r.f.root(), &v011(), Some(&gate), false));
    assert!(finished.made_release);
    assert_eq!(*r.forge.events.borrow(), [
        "release v0.1.1".to_string(),
        format!("attach {ENG}"),
        format!("attach {ENG2}")
    ]);
}

#[test]
fn a_file_missing_from_the_release_is_attached_from_its_kept_copy_without_a_build() {
    // Mutation: a build made where the kept copy has the tag's digest, a copy of another digest
    // attached, or a copy left kept after its attach fails here.
    let (r, gate) = stopped_at_the_attach();
    let builds = r.calls.made("cargo").len();
    let finished = finish(&r, &gate);
    assert_eq!(finished.attached, [ENG, ENG2]);
    assert_eq!(*r.forge.events.borrow(), [
        format!("attach {ENG}"),
        format!("attach {ENG2}")
    ]);
    for (tag, _, bytes) in r.forge.attached.borrow().iter() {
        assert_eq!(tag, "v0.1.1");
        assert_eq!(bytes, BYTES);
    }
    assert_eq!(r.calls.made("cargo").len(), builds, "nothing built");
    assert!(
        !r.kept().join(ENG).exists(),
        "the copy is taken away once attached"
    );
}

#[test]
fn a_file_the_release_holds_is_neither_attached_nor_built_again() {
    // Mutation: a file attached or rebuilt though the release holds it fails here.
    let (r, gate) = stopped_at_the_attach();
    std::fs::remove_dir_all(r.kept()).unwrap();
    let builds = r.calls.made("cargo").len();
    *r.forge.holds.borrow_mut() = Some(vec![ENG.to_string(), ENG2.to_string()]);
    let finished = finish(&r, &gate);
    assert_eq!(finished.held, [ENG, ENG2]);
    assert!(finished.attached.is_empty());
    assert!(r.forge.attached.borrow().is_empty());
    assert_eq!(r.calls.made("cargo").len(), builds, "nothing built");
}

#[test]
fn a_file_with_no_kept_copy_is_built_from_the_tags_tree_and_attached_where_its_digest_is_the_tags()
{
    // Mutation: a build of the trunk's tree and not the tag's, a build that is attached whatever
    // its digest, or a rebuilt copy left kept fails here.
    let (r, gate) = stopped_at_the_attach();
    let at_the_tag = r.f.git(&["show", "v0.1.1:Cargo.toml"]);
    std::fs::write(
        r.f.root().join("Cargo.toml"),
        format!("{at_the_tag}\n# after the release\n"),
    )
    .unwrap();
    r.f.git(&["commit", "--quiet", "-am", "feat: after the release"]);
    std::fs::remove_dir_all(r.kept()).unwrap();
    let builds = r.calls.made("cargo").len();
    let finished = finish(&r, &gate);
    assert_eq!(
        r.calls.made("cargo").len(),
        builds + 2,
        "each file built once"
    );
    let (_, manifest) = r.calls.snapshot.borrow().clone().unwrap();
    assert_eq!(
        manifest.trim_end(),
        at_the_tag.trim_end(),
        "the tree built is the tag's"
    );
    assert_eq!(finished.attached, [ENG, ENG2]);
    assert!(finished.left_off.is_empty());
    for (_, _, bytes) in r.forge.attached.borrow().iter() {
        assert_eq!(bytes, BYTES);
    }
    assert!(!r.kept().join(ENG).exists());
}

#[test]
fn a_rebuild_whose_digest_is_not_the_tags_is_left_off_and_named() {
    // Mutation: a file attached whatever its digest, or left off without being named, fails here.
    let (r, gate) = stopped_at_the_attach();
    std::fs::remove_dir_all(r.kept()).unwrap();
    *r.calls.bytes.borrow_mut() = b"another file".to_vec();
    let finished = finish(&r, &gate);
    assert!(finished.attached.is_empty());
    assert!(r.forge.attached.borrow().is_empty());
    let named: Vec<&str> = finished.left_off.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(named, [ENG, ENG2]);
    assert!(
        finished.left_off[0].why.contains("digest"),
        "{}",
        finished.left_off[0].why
    );
    assert!(
        !r.kept().join(ENG).exists(),
        "the copy that is not the tag's is not kept"
    );
    assert_eq!(
        finished.rows.len(),
        2,
        "the release is finished all the same"
    );
}

#[test]
fn a_package_no_registry_serves_is_published_and_one_it_serves_is_not() {
    // Mutation: every package published whatever the registry serves, or none, fails here.
    let (r, gate) = stopped_at_the_attach();
    let finished = finish(&r, &gate);
    assert!(
        finished.published.is_empty(),
        "served, so nothing to publish"
    );
    assert_eq!(publishes(&r), 0);
    let calls = Cell::new(0);
    let served = |_: Registry, _: &str, _: &Version| -> Result<bool, Unreachable> {
        calls.set(calls.get() + 1);
        Ok(calls.get() > 1)
    };
    let finished = done(finish_of(&r, &v011(), Some(&gate), &served, false));
    assert_eq!(finished.published, [(
        Registry::CratesIo,
        "x".to_string(),
        v011()
    )]);
    assert_eq!(publishes(&r), 1);
}

#[test]
fn the_tag_and_the_release_line_and_the_clone_are_never_moved() {
    // Mutation: a run that tags again, moves a branch of the clone or the remote's release line,
    // switches the clone's branch, or leaves its checkout of the tag behind fails here.
    let (r, gate) = stopped_at_the_attach();
    let refs = |f: &Fixture| {
        (
            crate::testing::git_at(f.origin(), &["rev-parse", "main"])
                .unwrap()
                .stdout,
            crate::testing::git_at(f.origin(), &["rev-parse", "refs/tags/v0.1.1"])
                .unwrap()
                .stdout,
            crate::testing::git_at(f.origin(), &["rev-parse", "dev"])
                .unwrap()
                .stdout,
            f.git(&["rev-parse", "main"]),
            f.git(&["rev-parse", "dev"]),
            f.git(&["rev-parse", "refs/tags/v0.1.1"]),
            f.git(&["branch", "--show-current"]),
            f.git(&["status", "--porcelain"]),
        )
    };
    let before = refs(&r.f);
    finish(&r, &gate);
    assert_eq!(refs(&r.f), before);
    assert_eq!(
        r.f.git(&["worktree", "list"]).lines().count(),
        1,
        "the checkout of the tag is taken away"
    );
}

#[test]
fn a_version_no_tag_names_and_a_tag_off_the_release_line_are_refused() {
    // Mutation: a tag taken for any version, or one taken whatever line it is on, fails here.
    let (r, gate) = stopped_at_the_attach();
    let err = finish_of(
        &r,
        &Version::new(9, 9, 9),
        Some(&gate),
        &|_, _, _| Ok(true),
        false,
    )
    .unwrap_err();
    assert!(
        matches!(err, ReleaseError::NoTag(ref v) if v == "9.9.9"),
        "{err}"
    );
    std::fs::write(r.f.root().join("later.rs"), "// later").unwrap();
    r.f.git(&["add", "later.rs"]);
    r.f.git(&["commit", "--quiet", "-m", "feat: a commit the release line lacks"]);
    r.f.git(&["tag", "-a", "v0.2.0", "-m", "v0.2.0", "dev"]);
    r.f.git(&["push", "--quiet", "origin", "refs/tags/v0.2.0"]);
    let err = finish_of(
        &r,
        &Version::new(0, 2, 0),
        Some(&gate),
        &|_, _, _| Ok(true),
        false,
    )
    .unwrap_err();
    assert!(
        matches!(err, ReleaseError::NotOnTheLine { ref tag, .. } if tag == "v0.2.0"),
        "{err}"
    );
    assert!(
        r.forge.events.borrow().is_empty(),
        "nothing was asked of the forge"
    );
}

#[test]
fn the_tag_a_version_names_is_found_in_the_clone_or_on_the_remote_alone() {
    // Mutation: a search of the clone alone, a version taken for another's tag, or a remote that
    // cannot be asked taken as an error fails here.
    let (r, _) = stopped_at_the_attach();
    let root = r.f.root();
    let found = |remote: &str, v: &Version| resume::tag_of(root, remote, v).unwrap();
    assert_eq!(found("origin", &v011()).as_deref(), Some("v0.1.1"));
    r.f.git(&["tag", "-d", "v0.1.1"]);
    assert_eq!(
        found("origin", &v011()).as_deref(),
        Some("v0.1.1"),
        "on the remote alone"
    );
    assert_eq!(found("origin", &Version::new(9, 9, 9)), None);
    assert_eq!(
        found("nowhere", &v011()),
        None,
        "a remote that cannot be asked"
    );
}

#[test]
fn no_green_gate_run_on_the_release_refuses_before_anything_moves() {
    // Mutation: a run that goes on without the gate run, or takes a red one or one of another
    // commit, fails here.
    let (r, gate) = stopped_at_the_attach();
    for run in [None, Some(green_run("0000000"))] {
        let err = finish_of(&r, &v011(), run.as_ref(), &|_, _, _| Ok(true), false).unwrap_err();
        assert!(matches!(err, ReleaseError::NoGreenRun { .. }), "{err}");
    }
    let mut red = gate.clone();
    red.verdict = Verdict::Red;
    let err = finish_of(&r, &v011(), Some(&red), &|_, _, _| Ok(true), false).unwrap_err();
    assert!(
        matches!(err, ReleaseError::NoGreenRun {
            found: Some(Verdict::Red),
            ..
        }),
        "{err}"
    );
    assert!(r.forge.events.borrow().is_empty());
    assert_eq!(publishes(&r), 0);
}

#[test]
fn a_dry_run_gives_the_plan_of_the_tag_and_moves_nothing() {
    // Mutation: a dry run that finishes the release fails here.
    let (r, gate) = stopped_at_the_attach();
    let Finish::Planned(plan) =
        finish_of(&r, &v011(), Some(&gate), &|_, _, _| Ok(false), true).unwrap()
    else {
        panic!("a dry run finished the release");
    };
    assert_eq!(plan.tag, "v0.1.1");
    assert_eq!(plan.next, v011());
    assert_eq!(plan.publishes, [(
        Registry::CratesIo,
        "x".to_string(),
        v011()
    )]);
    assert!(r.forge.events.borrow().is_empty());
    assert!(r.runner.0.borrow().is_empty());
    assert_eq!(r.f.git(&["worktree", "list"]).lines().count(), 1);
}
