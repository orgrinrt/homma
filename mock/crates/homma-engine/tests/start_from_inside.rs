//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start from inside the steps: a step running `homma start`, `homma start prompt` or `homma
//! start wait` in its own tree is refused with exit 1 and the line, and the run goes on; the same
//! verbs in another tree of the clone are not refused; `held` and `show` from a step answer.

#![cfg(unix)]

mod support;

use std::path::Path;

use support::runs::{passed, verb_in, worktree};
use support::start::{TABLE, run_in, said, with_agent_classes};
use support::steps::{marks, step, with_steps};

/// The line the three verbs refuse with inside the steps of their own tree.
const REFUSED: &str = "a step may not start, prompt or wait on a start of its own tree";

/// What the step `a` writes of each verb it runs: the verb's name, its exit and what it printed,
/// into a file of that name under the root. `$OTHER` names another tree of the clone. Each verb is
/// bounded by twenty seconds, so a `wait` on its own tree that is not refused ends with the bound's
/// exit rather than holding the test for ever, and the step does its verbs at its first run alone,
/// so a `start` that is not refused, which binds under the step and runs it again, ends there.
const SCRIPT: &str = r#"
[ -e "$ROOT/a-ran" ] && exit 0
touch "$ROOT/a-ran"
run() { name=$1; shift; timeout 20 "$FIXTURE_BIN" --config "$ROOT/homma.toml" start "$@" < /dev/null > "$ROOT/out.$name" 2>&1; echo $? > "$ROOT/code.$name"; }
run own-start
run own-prompt prompt --text
run own-wait wait
run own-held held
run own-show show
cd "$OTHER"
run other-wait wait
echo '{"source":"resume"}' | "$FIXTURE_BIN" --config "$ROOT/homma.toml" start > "$ROOT/out.other-start" 2>&1; echo $? > "$ROOT/code.other-start"
run other-prompt prompt --text
exit 0
"#;

/// What the step wrote of the verb `name`: its exit and its output.
fn of(root: &Path, name: &str) -> (String, String) {
    let read = |what: &str| std::fs::read_to_string(root.join(format!("{what}.{name}"))).unwrap();
    (read("code").trim().to_string(), read("out"))
}

#[test]
fn a_step_may_not_start_prompt_or_wait_on_its_own_tree_and_may_in_another() {
    // Mutation: with no refusal, the step's own `wait` waits on itself for ever and the outer `wait`
    // never returns; its own `start` binds under itself and hands the plan on again; each check of
    // the refusal line below fails on a verb that ran.
    let d = with_steps(
        TABLE,
        &[step("a", &["sh", "-c", SCRIPT], ""), marks("b", "after = [\"a\"]")],
        &[],
    );
    with_agent_classes(d.path());
    let root = d.path();
    let parent = tempfile::tempdir().unwrap();
    let other = worktree(root, parent.path(), "other");
    let bin = assert_cmd::cargo::cargo_bin("homma-engine");
    let vars = [
        ("FIXTURE_BIN", bin.to_str().unwrap()),
        ("ROOT", root.to_str().unwrap()),
        ("OTHER", other.to_str().unwrap()),
    ];
    passed(&run_in(
        root,
        root,
        None,
        &[],
        "{\"source\":\"startup\"}",
        &vars,
    ));
    let waited = verb_in(root, root, &["wait"]);
    passed(&waited);
    for own in ["own-start", "own-prompt", "own-wait"] {
        let (code, out) = of(root, own);
        assert_eq!(code, "1", "{own}: {out}");
        assert!(out.contains(REFUSED), "{own}: {out}");
    }
    // The run went on: the step after `a` ran.
    assert_eq!(
        support::steps::ran(root),
        vec!["b".to_string()],
        "{}",
        said(&waited)
    );
    // `held` and `show` only read, and answer inside the steps as outside.
    let (code, out) = of(root, "own-held");
    assert_eq!(code, "2", "{out}");
    assert!(out.contains("the step `a` runs"), "{out}");
    let (code, out) = of(root, "own-show");
    assert_eq!(code, "0", "{out}");
    assert!(out.contains("run = "), "{out}");
    // In another tree of the clone the three verbs run as they do anywhere.
    for elsewhere in ["other-wait", "other-start", "other-prompt"] {
        let (_, out) = of(root, elsewhere);
        assert!(!out.contains(REFUSED), "{elsewhere}: {out}");
    }
    let (code, out) = of(root, "other-start");
    assert_eq!(code, "0", "{out}");
    let _ = verb_in(root, &other, &["wait"]);
}
