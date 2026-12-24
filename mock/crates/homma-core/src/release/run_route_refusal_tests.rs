//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What the release refuses where the forge route's tag is not the one it asked for: a tag the
//! remote holds on another commit, a route that answers done and makes none, and a route that
//! fails every way.

use super::*;

#[test]
fn a_tag_the_remote_holds_on_another_commit_refuses_the_release() {
    // Mutation: the fetched tag taken as made wherever it points, which
    // reports a release whose tag names some other commit as done.
    let f = Fixture::new();
    let tip = f.git(&["rev-parse", "dev"]);
    let elsewhere = f.git(&["rev-parse", "v0.1.0^{commit}"]);
    let made = crate::testing::git_at(f.origin(), &[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "tag",
        "-a",
        "v0.1.1",
        &elsewhere,
        "-m",
        "v0.1.1",
    ])
    .unwrap();
    assert!(made.ok(), "{}", made.log());
    let mut runner = Routed::new(&f);
    runner.makes_tag = false;
    let p = published();
    let writes = ByRoute {
        route:  Path::new(ROUTE),
        runner: &runner,
    };
    let s = setup(&runner, &writes, &p, "dev");
    let err = release(&s, f.root(), Level::Patch, Some(&green_run(&tip)), false).unwrap_err();
    assert!(
        matches!(&err, ReleaseError::TagElsewhere { tag, at, .. } if tag == "v0.1.1" && *at == elsewhere),
        "{err}"
    );
    assert!(
        !runner
            .calls
            .borrow()
            .iter()
            .any(|(c, _)| c.starts_with(&format!("{ROUTE} release"))),
        "no release was asked for on a tag that names another commit"
    );
    assert!(
        git::tag_target(f.root(), "v0.1.1").is_err(),
        "the clone keeps no version tag on the wrong commit"
    );
    assert_eq!(
        git::current_branch(f.root()).unwrap().as_deref(),
        Some("dev")
    );
}

#[test]
fn a_route_that_answers_done_and_made_no_tag_stops_the_release() {
    // Mutation: the route's answer taken on its word, which reports a release
    // with no tag anywhere as done.
    let f = Fixture::new();
    let tip = f.git(&["rev-parse", "dev"]);
    let mut runner = Routed::new(&f);
    runner.makes_tag = false;
    let p = published();
    let writes = ByRoute {
        route:  Path::new(ROUTE),
        runner: &runner,
    };
    let s = setup(&runner, &writes, &p, "dev");
    let err = release(&s, f.root(), Level::Patch, Some(&green_run(&tip)), false).unwrap_err();
    assert!(
        matches!(&err, ReleaseError::Git(GitError::Missing(what)) if what.contains("the tag `v0.1.1`")),
        "the remote's answer about the tag is what refuses: {err}"
    );
    let root = f.root().to_string_lossy().into_owned();
    let calls = runner.calls.borrow();
    assert!(
        calls
            .iter()
            .any(|(c, _)| c.starts_with(&format!("{ROUTE} tag {root} v0.1.1 "))),
        "the route was asked for the tag: {calls:?}"
    );
    assert!(
        !calls
            .iter()
            .any(|(c, _)| c.starts_with(&format!("{ROUTE} release"))),
        "no release was asked for on a tag nobody made: {calls:?}"
    );
    assert!(git::tag_target(f.root(), "v0.1.1").is_err());
    assert_eq!(
        git::current_branch(f.root()).unwrap().as_deref(),
        Some("dev")
    );
}

#[test]
fn a_forge_route_that_fails_every_way_stops_the_release_with_its_words() {
    // Mutation: the route's refusal ignored, which reports a release with no
    // tag as done.
    let f = Fixture::new();
    let tip = f.git(&["rev-parse", "dev"]);
    let mut runner = Routed::new(&f);
    runner.said = Some("forge-route: tag o/x v0.1.1: git: HTTP 403; forge-write: 401 unauthorized");
    let p = published();
    let writes = ByRoute {
        route:  Path::new(ROUTE),
        runner: &runner,
    };
    let s = setup(&runner, &writes, &p, "dev");
    let err = release(&s, f.root(), Level::Patch, Some(&green_run(&tip)), false).unwrap_err();
    assert!(
        matches!(&err, ReleaseError::Route(said) if said.contains("forge-write: 401 unauthorized")),
        "{err}"
    );
    let calls = runner.calls.borrow();
    assert!(
        !calls.iter().any(|(c, _)| {
            c.starts_with(&format!("{ROUTE} release")) || c.starts_with("cargo publish")
        }),
        "nothing after the tag ran: {calls:?}"
    );
    assert_eq!(
        git::current_branch(f.root()).unwrap().as_deref(),
        Some("dev")
    );
}
