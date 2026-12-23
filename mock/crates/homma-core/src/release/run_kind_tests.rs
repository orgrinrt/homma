//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! What kind of release each run makes through the forge client: a pre-release where the version
//! it releases has a pre-release part, the repo's or a line's of its own, and a full one where not,
//! by the run that makes the tag and by the one that finishes it.

use super::*;
use crate::release::lines::tests::Repo;
use crate::release::plan::Aim;
use crate::release::resume::{self, Finish};

/// A release of the fixture for `aim`, over `forge`, with the gate run it was made over.
fn released(f: &Fixture, forge: &Recorder, aim: impl Into<Aim>) -> GateRun {
    let runner = Fake(RefCell::new(Vec::new()));
    let gate = green_run(&f.git(&["rev-parse", "dev"]));
    let (p, w) = (published(), client(forge));
    release(
        &setup(&runner, &w, &p, "dev"),
        f.root(),
        aim,
        Some(&gate),
        false,
    )
    .unwrap()
    .unwrap();
    gate
}

fn tags(forge: &Recorder) -> Vec<String> {
    forge
        .releases
        .borrow()
        .iter()
        .map(|r| r.0.clone())
        .collect()
}

#[test]
fn a_run_of_a_candidate_makes_a_pre_release_and_one_of_a_stable_version_a_full_release() {
    // Mutation: the version left out of what the client is handed, or another than the run's.
    let f = Fixture::new();
    let forge = Recorder::default();
    released(&f, &forge, "0.2.0-rc.1".parse::<Version>().unwrap());
    assert_eq!(tags(&forge), ["v0.2.0-rc.1"]);
    assert_eq!(*forge.candidates.borrow(), ["v0.2.0-rc.1"]);

    let f = Fixture::new();
    let forge = Recorder::default();
    released(&f, &forge, Level::Patch);
    assert_eq!(tags(&forge), ["v0.1.1"]);
    assert!(forge.candidates.borrow().is_empty());
}

#[test]
fn a_run_of_two_lines_makes_each_release_of_the_kind_of_its_own_version() {
    // Mutation: the repo's version handed on for a line's release fails here.
    let r = Repo::new();
    r.write("lib.rs", "// t, changed\n");
    r.commit("fix: a thing");
    r.git(&["push", "--quiet", "origin", "dev"]);
    let runner = Fake(RefCell::new(Vec::new()));
    let forge = Recorder::default();
    let mut p = Published::default();
    for (name, held) in [
        ("t", vec![Version::new(0, 1, 0)]),
        ("t-s", vec![Version::new(0, 1, 0)]),
        ("t-p", Vec::new()),
    ] {
        p.versions.insert((Registry::CratesIo, name.into()), held);
    }
    let gate = green_run(&r.git(&["rev-parse", "dev"]));
    let w = client(&forge);
    release(
        &setup(&runner, &w, &p, "dev"),
        r.root(),
        Level::Patch,
        Some(&gate),
        false,
    )
    .unwrap()
    .unwrap();
    assert_eq!(tags(&forge), ["v0.1.1", "t-p-v0.0.1-rc.1"]);
    assert_eq!(*forge.candidates.borrow(), ["t-p-v0.0.1-rc.1"]);
}

#[test]
fn a_run_that_finishes_a_release_makes_it_of_the_kind_of_the_version_it_names() {
    // Mutation: the finishing run handing on no version, or one of its own, fails here.
    for (aim, tag, candidate) in [("0.2.0-rc.1", "v0.2.0-rc.1", true), ("0.1.1", "v0.1.1", false)] {
        let version: Version = aim.parse().unwrap();
        let f = Fixture::new();
        let gate = released(&f, &Recorder::default(), version.clone());
        // the forge holds no release on the tag, as where the run stopped after it
        let forge = Recorder::default();
        let runner = Fake(RefCell::new(Vec::new()));
        let (p, w) = (published(), client(&forge));
        let s = setup(&runner, &w, &p, "dev");
        let Finish::Done(done) =
            resume::finish(&s, f.root(), &version, Some(&gate), false).unwrap()
        else {
            panic!("a dry run came back");
        };
        assert!(done.made_release);
        assert_eq!(tags(&forge), [tag]);
        assert_eq!(!forge.candidates.borrow().is_empty(), candidate, "{tag}");
    }
}
