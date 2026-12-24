//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where a call lands for a row whose failure refuses it: a place that may be its repository's own is
//! taken for its own, and for a row under no such rule as it was.

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use super::rule_tests::{RULES, plant, row, written};
use crate::cmd::aggregate::chains_tests::run_with_payload;

/// A workspace with the repositories `acre` and `bran`, and the wrapper of a row narrowed to `acre` under
/// one rule.
struct Laid {
    /// Held so the directory outlives the wrapper.
    ws:      tempfile::TempDir,
    marker:  PathBuf,
    wrapper: PathBuf,
}

impl Laid {
    fn under(rule: &str) -> Self {
        let ws = tempfile::tempdir().unwrap();
        for dir in ["acre/src", "bran/src"] {
            std::fs::create_dir_all(ws.path().join(dir)).unwrap();
        }
        let marker = plant(ws.path());
        let wrapper = written(ws.path(), &row(&format!("repos = [\"acre\"]\n{rule}")));
        Self {
            ws,
            marker,
            wrapper,
        }
    }

    fn root(&self) -> &Path {
        self.ws.path()
    }

    /// Whether the hook runs for `input` in the directory `cwd`.
    fn lands(&self, cwd: &Path, input: &serde_json::Value) -> bool {
        let _ = std::fs::remove_file(&self.marker);
        let call = serde_json::json!({ "cwd": cwd, "tool_input": input });
        let out = run_with_payload(&self.wrapper, &call.to_string(), &[]);
        assert_eq!(out.status.code(), Some(0), "{input}: {out:?}");
        self.marker.exists()
    }

    /// The same for the shell call `command`, in which `WS` is the workspace.
    fn runs(&self, cwd: &str, command: &str) -> bool {
        let root = self.root().display().to_string();
        let command = command.replace("WS", &root);
        let cwd = if cwd.is_empty() { self.root().to_path_buf() } else { self.root().join(cwd) };
        self.lands(&cwd, &serde_json::json!({ "command": command }))
    }
}

/// The two rules: one that says nothing of a failure, and one that refuses for it.
fn both() -> [(Laid, bool); 2] {
    [RULES[0], RULES[3]].map(|(rule, refuses)| (Laid::under(rule), refuses))
}

// Mutation that fails it: any one of the ways a word reaches the repository left out, or one of them read for
// a row that says nothing of its failure.
#[test]
fn a_word_that_may_be_the_repository_lands_in_it_for_a_row_that_blocks_alone() {
    for (laid, refuses) in both() {
        for (cwd, command) in [
            // A directory above it.
            ("", "rm -rf ."),
            ("", "rm -rf ./"),
            ("", "rm -rf /"),
            ("", "rm -rf WS"),
            ("bran", "rm -rf WS/"),
            ("bran", "cd WS && rm -rf acre/src"),
            // A glob whose parts match, as far as the shorter goes.
            ("", "rm -rf *"),
            ("", "rm -rf ac*"),
            ("", "rm -rf acr?/src"),
            ("", "rm -rf [a-c]cre/src/x"),
            ("", "rm -rf */src"),
            ("bran", "rm -rf WS/a*"),
            // A brace, a list or a range, and one in another.
            ("", "rm -rf {acre,x}/src"),
            ("", "rm -rf {x,{y,acre}}"),
            ("", "rm -rf acr{d..f}"),
            // One that names it nowhere is read as any other is.
            ("", "rm -rf {bran,x}/src"),
            // What the shell joins.
            ("", "rm -rf ac\\re/src"),
            ("", "rm -rf ac\"\"re/src"),
            ("", "rm -rf 'ac're"),
            ("bran", "rm -rf WS/\"acre\"/src"),
            ("", "rm -rf ac\\\nre"),
        ] {
            assert_eq!(laid.runs(cwd, command), refuses, "{command:?} in `{cwd}`");
        }
    }
}

// Mutation that fails it: every word taken for the repository's, or one that only begins as it does.
#[test]
fn a_word_that_is_another_repository_s_lands_nowhere_under_either_rule() {
    for (laid, _) in both() {
        for (cwd, command) in [
            ("", "ls bran"),
            ("", "rm -rf br*"),
            ("", "rm -rf br{an,x}/src"),
            ("", "rm -rf br\"\"an"),
            ("", "rm -rf WS/bran"),
            ("", "rm -rf WS/br*/src"),
            ("", "rm *.md && ls ? [x] acres acr"),
            ("", "[ -f bran/x ] && echo a,b"),
            ("", "curl -d '{\"a\":1,\"b\":2}' bran"),
            ("bran", "rm -rf src/* ./x"),
            ("bran", "rm -rf ./acre a*"),
        ] {
            assert!(!laid.runs(cwd, command), "{command:?} in `{cwd}`");
        }
        // The control, by a word every rule sees.
        assert!(laid.runs("", "ls acre"));
        assert!(laid.runs("bran", "ls ../acre"));
    }
}

// Mutation that fails it: a place compared as it is written alone, or one that is not there yet passed over.
#[test]
fn a_link_that_leads_into_the_repository_is_followed_for_a_row_that_blocks() {
    for (laid, refuses) in both() {
        let root = laid.root().to_path_buf();
        let away = tempfile::tempdir().unwrap();
        symlink(root.join("acre"), root.join("linked")).unwrap();
        symlink(root.join("acre/src/file"), root.join("bran/file")).unwrap();
        symlink(&root, away.path().join("ws")).unwrap();
        for file in ["linked/x", "linked/new/dir/x", "bran/file", "linked"] {
            let input = serde_json::json!({ "file_path": root.join(file) });
            assert_eq!(laid.lands(&root, &input), refuses, "{file}");
            let input = serde_json::json!({ "file_path": file });
            assert_eq!(laid.lands(&root, &input), refuses, "{file} by its name");
        }
        let ls = serde_json::json!({ "command": "ls" });
        assert_eq!(laid.lands(&away.path().join("ws/acre"), &ls), refuses);
        assert_eq!(laid.lands(&root.join("linked/src"), &ls), refuses);
        assert_eq!(
            laid.lands(
                &away.path().join("ws"),
                &serde_json::json!({ "command": "rm -rf acre" })
            ),
            refuses
        );
        for elsewhere in ["bran/x", "bran/new/x", "acres"] {
            let input = serde_json::json!({ "file_path": root.join(elsewhere) });
            assert!(!laid.lands(&root, &input), "{elsewhere}");
        }
        assert!(!laid.lands(&away.path().join("ws/bran"), &ls));
    }
}

// Mutation that fails it: a link that leads to itself followed without end.
#[test]
fn a_link_that_leads_nowhere_is_a_place_like_any_other() {
    let laid = Laid::under(RULES[3].0);
    let root = laid.root().to_path_buf();
    symlink(root.join("round"), root.join("round")).unwrap();
    symlink(root.join("gone"), root.join("away")).unwrap();
    for file in ["round", "round/x", "away"] {
        let input = serde_json::json!({ "file_path": root.join(file) });
        assert!(!laid.lands(&root, &input), "{file}");
    }
}
