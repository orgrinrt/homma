//! The body of the forge release: the changelog's block where it fits the bound, and its head
//! cut at a line and closed by the line that says where the whole block is where it does not,
//! made alike by the run and by the run that finishes a release its tag began, with the file
//! keeping the whole block either way.

use std::num::NonZeroU64;

use super::*;
use crate::release::plan::PlanError;
use crate::release::resume::{self, Finish};

/// The closing line of the repository's file at `v0.1.1`.
const CLOSING: &str = "The whole block is in `CHANGELOG.md` at `v0.1.1`.";

fn bound(n: u64) -> NonZeroU64 {
    NonZeroU64::new(n).unwrap()
}

/// `n` more commits on `dev`, pushed, so the block of the release is long.
fn more_commits(f: &Fixture, n: usize) {
    for i in 0 .. n {
        std::fs::write(f.root().join(format!("g{i}.rs")), "// x").unwrap();
        f.git(&["add", "."]);
        f.git(&["commit", "--quiet", "-m", &format!("fix: change number {i}")]);
    }
    f.git(&["push", "--quiet", "origin", "dev"]);
}

#[test]
fn a_block_over_the_bound_is_cut_in_the_release_and_kept_whole_in_the_file() {
    // Mutations: the body handed whole, which is over the bound; the file written from the cut
    // body, which then lacks the oldest commit line; no closing line.
    let f = Fixture::new();
    more_commits(&f, 12);
    let tip = f.git(&["rev-parse", "dev"]);
    let runner = Routed::new(&f);
    let p = published();
    let writes = ByRoute {
        route:  Path::new(ROUTE),
        runner: &runner,
    };
    let s = Setup {
        body_max: bound(300),
        ..setup(&runner, &writes, &p, "dev")
    };
    release(&s, f.root(), Level::Patch, Some(&green_run(&tip)), false)
        .unwrap()
        .unwrap();
    let root = f.root().to_string_lossy().into_owned();
    let calls = runner.calls.borrow();
    let notes = calls
        .iter()
        .find(|(c, _)| *c == format!("{ROUTE} release {root} v0.1.1"))
        .and_then(|(_, n)| n.clone())
        .expect("the route was asked for the release, with notes");
    let file = f.git(&["show", "dev:CHANGELOG.md"]);
    let block = changelog::newest_block(&file).expect("the changelog holds the block");
    assert!(block.len() > 300, "the block is over the bound: {block}");
    assert!(notes.len() <= 300, "{} bytes: {notes}", notes.len());
    let (head, closing) = notes.rsplit_once("\n\n").unwrap();
    assert_eq!(closing, CLOSING);
    assert!(
        block.starts_with(head) && head.len() < block.len(),
        "the notes are the head of the block:\n{notes}"
    );
    assert_eq!(
        block.as_bytes().get(head.len()),
        Some(&b'\n'),
        "cut at a line"
    );
    assert!(
        file.contains("fix: change number 0"),
        "the file keeps the oldest line"
    );
    assert!(!notes.contains("fix: change number 0"), "the body does not");
}

#[test]
fn a_bound_too_small_for_the_heading_and_the_closing_line_refuses_the_plan() {
    // Mutation: the bound checked at step 7, after the bump, the merge and the tag have moved.
    let f = Fixture::new();
    let tip = f.git(&["rev-parse", "dev"]);
    let runner = Fake(RefCell::new(Vec::new()));
    let forge = Recorder::default();
    let p = published();
    let writes = client(&forge);
    let s = Setup {
        body_max: bound(20),
        ..setup(&runner, &writes, &p, "dev")
    };
    let err = release(&s, f.root(), Level::Patch, Some(&green_run(&tip)), false).unwrap_err();
    let needs = "## 0.1.1 (2026-09-02)".len() + 2 + CLOSING.len();
    match &err {
        ReleaseError::Plan(PlanError::Body(e)) => {
            assert_eq!((e.bound, e.needs), (20, needs as u64));
        },
        other => panic!("not the bound's refusal: {other}"),
    }
    let said = err.to_string();
    assert!(
        said.contains("body_max_bytes") && said.contains("20") && said.contains(&needs.to_string()),
        "{said}"
    );
    assert_eq!(f.git(&["rev-parse", "dev"]), tip, "no bump");
    assert_eq!(f.git(&["rev-parse", "origin/dev"]), tip, "no push");
    assert_eq!(f.git(&["tag", "--list"]), "v0.1.0", "no tag");
    assert!(!f.root().join("CHANGELOG.md").exists());
    assert!(runner.0.borrow().is_empty() && forge.releases.borrow().is_empty());
}

/// A finishing run of `v0.1.1` over `r`, with the body of a release bounded at `max`.
fn finish_at(r: &Run, gate: &GateRun, max: u64) -> Result<Finish, ReleaseError> {
    finish_dated(r, gate, max, "2026-09-02")
}

/// The same, the plan's own block headed with `date` where the run was made on another day.
fn finish_dated(r: &Run, gate: &GateRun, max: u64, date: &str) -> Result<Finish, ReleaseError> {
    let p = published();
    let w = client(&r.forge);
    let mut s = setup(&r.runner, &w, &p, "dev");
    s.builder = &r.calls;
    s.cache = r.cache.path();
    s.profile = profile(r.base_url);
    s.date = date;
    s.body_max = bound(max);
    resume::finish(&s, r.f.root(), &Version::new(0, 1, 1), Some(gate), false)
}

/// A release made and its forge release forgotten, its gate run, and the block its tag's file
/// holds, over `commits` more commits.
fn released_with(commits: usize) -> (Run, GateRun, String) {
    let r = two();
    more_commits(&r.f, commits);
    let gate = green_run(&r.f.git(&["rev-parse", "dev"]));
    r.release().unwrap();
    r.forge.releases.borrow_mut().clear();
    *r.forge.holds.borrow_mut() = None;
    let file = r.f.git(&["show", "v0.1.1:CHANGELOG.md"]);
    let block = changelog::newest_block(&file).unwrap().to_string();
    (r, gate, block)
}

#[test]
fn a_finishing_run_cuts_the_tags_block_as_the_run_does() {
    // Mutations: the block handed whole, as it was, which is over the bound.
    let (r, gate, block) = released_with(12);
    let max = block.len() as u64 - 40;
    finish_at(&r, &gate, max).unwrap();
    let made = changelog::body(&block, "CHANGELOG.md", "v0.1.1", bound(max)).unwrap();
    assert!(made.cut && made.text.len() as u64 <= max);
    let releases = r.forge.releases.borrow();
    assert_eq!(releases.len(), 1);
    assert_eq!(releases[0], ("v0.1.1".to_string(), made.text));
    assert!(releases[0].1.ends_with(CLOSING));
}

#[test]
fn a_finishing_run_over_a_block_within_the_bound_releases_it_whole() {
    // Mutations: a body taken from the plan, whose commits include the bump, where the file
    // holds the block; a closing line on a block that fits.
    let (r, gate, block) = released_with(3);
    finish_at(&r, &gate, block.len() as u64).unwrap();
    let releases = r.forge.releases.borrow();
    assert_eq!(releases.len(), 1);
    assert_eq!(
        releases[0].1, block,
        "the block the tag's file holds, byte for byte"
    );
}

#[test]
fn a_finishing_run_over_a_bound_too_small_refuses_before_it_releases_or_publishes() {
    // Mutation: the bound read at the release alone, after the tag is held.
    let (r, gate, _) = released_with(3);
    r.f.git(&["tag", "-d", "v0.1.1"]);
    r.runner.0.borrow_mut().clear();
    let err = finish_at(&r, &gate, 20).unwrap_err();
    assert!(matches!(err, ReleaseError::Body(_)), "{err}");
    assert!(r.f.git(&["tag", "--list", "v0.1.1"]).is_empty(), "no hold");
    assert!(r.forge.releases.borrow().is_empty(), "no release");
    assert!(r.runner.0.borrow().is_empty(), "nothing published");
}

#[test]
fn a_finishing_run_refuses_on_the_block_its_tags_file_holds_and_before_it_holds_the_tag() {
    // Mutation: the refusal decided on the plan's block, whose heading is shorter than the file's
    // here, so the run passes it, holds the tag and makes the body after.
    let (r, gate, block) = released_with(3);
    let heading = block.lines().next().unwrap().len() as u64;
    let closing = CLOSING.len() as u64;
    // the plan's heading is `## 0.1.1 (d)`, nine bytes shorter than the file's
    let max = heading + 2 + closing - 1;
    r.f.git(&["tag", "-d", "v0.1.1"]);
    r.runner.0.borrow_mut().clear();
    let err = finish_dated(&r, &gate, max, "d").unwrap_err();
    match &err {
        ReleaseError::Body(e) => assert_eq!((e.bound, e.needs), (max, max + 1)),
        other => panic!("not the bound's refusal on the file's block: {other}"),
    }
    assert!(r.f.git(&["tag", "--list", "v0.1.1"]).is_empty(), "no hold");
    assert!(r.forge.releases.borrow().is_empty(), "no release");
    assert!(r.runner.0.borrow().is_empty(), "nothing published");
}

#[test]
fn a_finishing_run_is_not_refused_for_a_plan_block_the_bound_cannot_hold_where_the_file_fits() {
    // Mutation: the refusal decided on the plan's block, whose heading is long here, where the
    // block the file holds fits the bound whole.
    let (r, gate, block) = released_with(3);
    let long = "2026-09-02 ".repeat(80);
    finish_dated(&r, &gate, block.len() as u64, &long).unwrap();
    let releases = r.forge.releases.borrow();
    assert_eq!(releases.len(), 1);
    assert_eq!(releases[0].1, block);
}
