//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What the regen writes and says of a row of the project whose script cannot run, or whose
//! repositories are not there.

use std::path::Path;

use homma_core::scope::Scope;

use super::rule_tests::{RULES, plant, row};
use super::*;
use crate::cmd::aggregate::tests::test_root;

// Mutation that fails it: a row that blocks skipped as any other that cannot run, so the regen that
// reports it takes its wrapper away; or one skipped whole for one repository that is not there.
#[test]
fn a_row_that_blocks_is_registered_and_reported_while_its_script_cannot_run() {
    let regen = |ws: &Path, extra: &str| {
        install_declared(
            &test_root(ws),
            "CLAUDE_PROJECT_DIR",
            &row(extra),
            &[("acre".to_string(), "acre".to_string())],
            &Scope::everything(),
        )
        .unwrap()
    };
    let name = ".claude/hooks/_declared--PreToolUse--scripts_guard.sh";
    for (rule, refuses) in RULES {
        let ws = tempfile::tempdir().unwrap();
        plant(ws.path());
        let there = regen(ws.path(), rule);
        assert!(there.problems.is_empty(), "{:?}", there.problems);
        let script = ws.path().join("scripts/guard");
        for (why, now) in [
            ("not executable", Some(("#!/usr/bin/env bash\n", 0o644))),
            ("empty file", Some(("", 0o755))),
            ("no file", None),
        ] {
            match now {
                Some((text, mode)) => homma_fixture::script(&script, text, mode),
                None => std::fs::remove_file(&script).unwrap(),
            }
            let d = regen(ws.path(), rule);
            assert_eq!(d.problems.len(), 1, "{rule}: {:?}", d.problems);
            assert!(d.problems[0].contains(why), "{rule}: {:?}", d.problems);
            assert_eq!(d.entries.len(), usize::from(refuses), "{rule}, {why}");
            assert_eq!(ws.path().join(name).exists(), refuses, "{rule}, {why}");
        }

        plant(ws.path());
        let d = regen(ws.path(), &format!("repos = [\"acre\", \"gone\"]\n{rule}"));
        assert_eq!(d.problems.len(), 1, "{rule}: {:?}", d.problems);
        assert!(d.problems[0].contains("`gone`"), "{:?}", d.problems);
        assert_eq!(d.entries.len(), usize::from(refuses), "{rule}, one gone");
        let d = regen(ws.path(), &format!("repos = [\"gone\"]\n{rule}"));
        assert_eq!(d.problems.len(), 1, "{rule}: {:?}", d.problems);
        assert!(
            d.entries.is_empty(),
            "{rule}: a row with no name left is widened"
        );
    }
}

// Mutation that fails it: a script that cannot run said to be registered all the same before the
// repositories of its row are looked at, where the row is then written nowhere.
#[test]
fn a_row_with_no_repository_here_is_said_to_be_not_registered_where_its_script_cannot_run() {
    for (rule, refuses) in RULES {
        for (scope, gone) in [(Scope::everything(), true), (Scope::named(["acre"]), false)] {
            let ws = tempfile::tempdir().unwrap();
            let regen = |repos: &str| {
                install_declared(
                    &test_root(ws.path()),
                    "CLAUDE_PROJECT_DIR",
                    &row(&format!("repos = {repos}\n{rule}")),
                    &[("acre".to_string(), "acre".to_string())],
                    &scope,
                )
                .unwrap()
            };
            let of_the_script = |d: &Declared| {
                d.problems
                    .iter()
                    .filter(|p| p.contains("names no file"))
                    .cloned()
                    .collect::<Vec<_>>()
            };
            let d = regen("[\"gone\"]");
            assert!(d.entries.is_empty(), "{rule}: {:?}", d.entries);
            let said = of_the_script(&d);
            assert_eq!(said.len(), 1, "{rule}: {:?}", d.problems);
            assert!(said[0].ends_with("; not registered"), "{rule}: {said:?}");
            // A repository that is gone is said as well by a row that blocks, and one outside the
            // scope by none.
            assert_eq!(
                d.problems.iter().any(|p| p.contains("`gone`")),
                gone && refuses,
                "{rule}: {:?}",
                d.problems
            );

            // The control: with one of its repositories here a row that blocks is written.
            let d = regen("[\"acre\", \"gone\"]");
            assert_eq!(d.entries.len(), usize::from(refuses), "{rule}");
            assert_eq!(
                of_the_script(&d)[0].contains("registered all the same"),
                refuses,
                "{rule}: {:?}",
                d.problems
            );
        }
    }
}
