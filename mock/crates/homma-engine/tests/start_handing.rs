//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Handing a failure on, once a kind until a start sees the kind pass: a step's failure handed by
//! the process of the steps, a miss that is no longer reported taken out of the file of ids handed,
//! and nothing kept where `[start] file` is unset.

mod support;

use support::handing::{
    TAKES,
    bare,
    filed,
    flaky,
    owed,
    started,
    took_ids,
    with_file,
    without_file,
};
use support::start::{run, said};
use support::steps::{step, wait};

fn create(root: &std::path::Path, name: &str) {
    std::fs::write(root.join(name), "").unwrap();
}

// Mutation: a hander that does not skip an id the file of ids handed holds hands the failing step
// at the second start too, which fails the second assertion.
#[test]
fn handing_a_step_failing_at_two_starts_is_handed_once_by_step_and_its_id() {
    let d = with_file(&[flaky("flaky", "")], "", TAKES);
    let root = d.path();
    started(root, "startup");
    assert_eq!(took_ids(root), ["step:flaky"]);
    started(root, "startup");
    assert_eq!(
        took_ids(root),
        ["step:flaky"],
        "not again at the next start"
    );
    assert_eq!(filed(root), ["step:flaky"]);
}

// Mutation: a start that does not take the id of a step that passed out of the file of ids handed
// never hands the step again, which fails the last assertion; a hander that takes it out where the
// step did not pass fails the middle one.
#[test]
fn handing_a_step_failing_passing_and_failing_again_is_handed_twice() {
    let d = with_file(&[flaky("flaky", "")], "", TAKES);
    let root = d.path();
    started(root, "startup");
    assert_eq!(took_ids(root), ["step:flaky"]);
    create(root, "ok");
    started(root, "startup");
    assert_eq!(
        filed(root),
        Vec::<String>::new(),
        "a step that passed leaves the file"
    );
    assert_eq!(took_ids(root), ["step:flaky"]);
    std::fs::remove_file(root.join("ok")).unwrap();
    started(root, "startup");
    assert_eq!(took_ids(root), ["step:flaky", "step:flaky"]);
}

// Mutation: a hander that reads only the steps of outcome failed leaves the reported step and the
// stopping one unhanded, which fails the set; one that hands a step that passed adds `step:fine`.
#[test]
fn handing_a_reported_step_and_a_stopping_one_are_handed_as_steps_and_a_pass_is_not() {
    let steps = [
        step("fine", &["sh", "-c", "true"], ""),
        step("rep", &["sh", "-c", "exit 1"], "miss = \"report\""),
        step("bad", &["sh", "-c", "exit 1"], ""),
        step("halt", &["sh", "-c", "exit 2"], "after = [\"rep\"]"),
    ];
    let d = with_file(&steps, "", TAKES);
    let root = d.path();
    started(root, "startup");
    let mut got = took_ids(root);
    got.sort();
    assert_eq!(got, ["step:bad", "step:halt", "step:rep"]);
    let lines = support::handing::took(root);
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("step:bad|") && l.contains("`bad`")),
        "the line names the step: {lines:?}"
    );
}

// Mutation: a start that takes a miss's id out only where the key is set elsewhere, or never,
// leaves the id in the file and hands nothing the second time it is missing, which fails the last
// assertion; one that takes it out where the miss is still reported fails the second.
#[test]
fn handing_a_miss_no_longer_reported_leaves_the_file_and_is_handed_again_when_it_comes_back() {
    let d = bare("", TAKES);
    let root = d.path();
    let payload = "{\"source\":\"startup\"}";
    let start = |vars: &[(&str, &str)]| {
        let out = run(root, &[], payload, vars);
        assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    };
    start(&[]);
    assert_eq!(took_ids(root), ["FIXTURE_REGION"]);
    start(&[]);
    assert_eq!(
        took_ids(root),
        ["FIXTURE_REGION"],
        "still reported, not again"
    );
    assert_eq!(filed(root), ["FIXTURE_REGION"]);
    start(&[("FIXTURE_REGION", "north")]);
    assert_eq!(filed(root), Vec::<String>::new(), "no longer reported");
    start(&[]);
    assert_eq!(took_ids(root), ["FIXTURE_REGION", "FIXTURE_REGION"]);
}

// Mutation: a start that takes the ids of every kind out where a miss is no longer reported takes
// the id of a failing step out too, so the step is handed at the second start, which fails the
// second assertion.
#[test]
fn handing_a_miss_passing_leaves_the_ids_of_other_kinds_where_they_are() {
    let d = with_file(&[flaky("flaky", "")], "", TAKES);
    let root = d.path();
    let vars: [(&str, &str); 0] = [];
    let miss = |region: bool| {
        let vars: &[(&str, &str)] = if region { &[("FIXTURE_REGION", "north")] } else { &vars };
        let out = run(root, &[], "{\"source\":\"startup\"}", vars);
        assert_eq!(out.status.code(), Some(0), "{}", said(&out));
        wait(root);
    };
    miss(false);
    let mut first = took_ids(root);
    first.sort();
    assert_eq!(first, ["FIXTURE_REGION", "step:flaky"]);
    miss(true);
    assert_eq!(filed(root), ["step:flaky"], "only the miss left");
    assert_eq!(took_ids(root).len(), 2, "the step is not handed again");
}

// Mutation: a step's failure handed where the key is unset writes the files, which fails both.
#[test]
fn handing_with_the_key_unset_keeps_nothing_for_a_failed_step() {
    let d = without_file(&[flaky("flaky", "")]);
    let root = d.path();
    started(root, "startup");
    assert!(!root.join(".git/homma/start-filed").exists());
    assert!(!root.join(".git/homma/start-owed.toml").exists());
    assert!(owed(root).is_empty());
}

// Mutation: a process of the steps that hands no removal hands nothing here; one that hands it as a
// step's kind fails the words; one that does not take its id out once it passes never hands it again,
// which fails the last assertion. The removal is refused by a working tree planted under a root of
// the sandbox, which is taken away once its `.git` is gone, and planted again.
#[cfg(target_os = "linux")]
#[test]
fn handing_a_removal_failing_at_two_starts_passing_and_failing_again_is_handed_twice() {
    use support::removals::{Sandbox, plant, removal};
    let sandbox = Sandbox::new();
    let roots = sandbox.base.join("roots");
    let clone = roots.join("clone");
    let planted = || plant(&clone.join(".git/HEAD"), "ref: refs/heads/dev\n");
    planted();
    let row = removal("clone", &[clone.to_str().unwrap()]);
    sandbox.given(&[&roots], "file = [\"scripts/file-it\"]\n", &["clone"], &[
        row,
    ]);
    support::start::program(&sandbox.repo, "scripts/file-it", TAKES);
    let removals = |ids: Vec<String>| -> Vec<String> {
        ids.into_iter()
            .filter(|i| i.starts_with("removal:"))
            .collect()
    };
    let repo = &sandbox.repo;
    sandbox.bind_and_wait();
    assert_eq!(removals(took_ids(repo)), ["removal:clone"]);
    sandbox.bind_and_wait();
    assert_eq!(removals(took_ids(repo)), ["removal:clone"], "once");
    assert_eq!(removals(filed(repo)), ["removal:clone"]);
    std::fs::remove_dir_all(clone.join(".git")).unwrap();
    sandbox.bind_and_wait();
    assert!(!clone.exists(), "the removal passed");
    assert!(
        removals(filed(repo)).is_empty(),
        "a removal that passed leaves the file"
    );
    planted();
    sandbox.bind_and_wait();
    assert_eq!(removals(took_ids(repo)), ["removal:clone", "removal:clone"]);
}
