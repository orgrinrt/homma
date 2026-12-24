//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Where a call lands for a row whose failure refuses it: a place that may be its repository's own is
//! taken for its own, and for a row under no such rule as it was.

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use super::rule_tests::{RULES, plant, row, written_for};
use crate::cmd::aggregate::chains_tests::run_with_payload;

/// A workspace with the repositories `acre` and `bran`, and the wrapper of a row narrowed to `acre` under
/// one rule.
struct Laid {
    /// Held so the directory outlives the wrapper.
    ws:      tempfile::TempDir,
    marker:  PathBuf,
    wrapper: PathBuf,
    /// Whether its rule refuses a call its hook fails on.
    blocks:  bool,
}

impl Laid {
    fn under(rule: &str) -> Self {
        Self::with(rule, "", "acre")
    }

    /// The same where the workspace's directory has `name` in it and `acre` lies at `path`.
    fn with(rule: &str, name: &str, path: &str) -> Self {
        let ws = tempfile::Builder::new().prefix(name).tempdir().unwrap();
        for dir in [path, "bran"] {
            std::fs::create_dir_all(ws.path().join(dir).join("src")).unwrap();
        }
        let marker = plant(ws.path());
        let table = row(&format!("repos = [\"acre\"]\n{rule}"));
        let wrapper = written_for(ws.path(), &table, path);
        Self {
            ws,
            marker,
            wrapper,
            blocks: rule == RULES[3].0,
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
            ("bran", "rm -rf \"WS\"/bran 'WS'/bran/src"),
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

// Mutation that fails it: a word that cannot reach the repository told by its first part alone, whatever the
// session's directory is: the root of the disk, before which there is nothing, or one that climbs.
#[test]
fn a_session_at_the_root_of_the_disk_or_in_a_directory_that_climbs_is_read_as_before() {
    for (laid, _) in both() {
        let root = laid.root().to_path_buf();
        let from_the_top = format!("rm -rf {}/acre", root.display()).replacen('/', "", 1);
        for (cwd, command) in [
            (Path::new("/").to_path_buf(), from_the_top.as_str()),
            (root.join("bran/.."), "rm -rf acre"),
            (root.join("bran/.."), "ls bran"),
            (root.join("bran/../acre"), "git clean"),
        ] {
            let input = serde_json::json!({ "command": command });
            assert!(laid.lands(&cwd, &input), "{command} in {}", cwd.display());
        }
        let input = serde_json::json!({ "command": "ls tmp" });
        assert_eq!(
            laid.lands(Path::new("/"), &input),
            root.starts_with("/tmp") && laid.blocks
        );
    }
}

// Mutation that fails it: a part of the ways a deeper repository is reached left out.
#[test]
fn a_repository_below_a_directory_of_the_workspace_is_reached_by_a_brace_a_glob_and_an_option() {
    for (rule, refuses) in [RULES[0], RULES[3]] {
        let laid = Laid::with(rule, "", "members/acre");
        for (cwd, command) in [
            ("", "rm -rf {members/acre,x}/src"),
            ("", "rm -rf {x,members/acre}/src"),
            ("bran", "rm -rf WS/{bran,members/acre}/src"),
            ("", "rm -rf {x,{y/z,members/acre}}"),
            ("", "rm -rf {members/acre,\"x\"}/src"),
            ("", "rm -rf **/src"),
            ("", "rm -rf mem**"),
            ("", "make -Cmembers/acre"),
            ("", "curl -d @members/acre/key x"),
            ("", "docker run -v ./members/acre:/x"),
            ("", "docker run -v WS/members/acre:/x"),
            ("", "rm -rf ~+/members/acre"),
        ] {
            assert_eq!(laid.runs(cwd, command), refuses, "{command:?} in `{cwd}`");
        }
        for command in ["rm -rf {members/bran,x}", "rm -rf bran**", "make -Cbran", "echo ~+/bran"] {
            // A brace with a slash in it may be any path from there.
            let lands = refuses && command.contains('{');
            assert_eq!(laid.runs("", command), lands, "{command:?}");
        }
    }
}

// Mutation that fails it: the words of a command parted where the workspace's own name holds a blank.
#[test]
fn a_workspace_with_a_blank_in_its_name_is_reached_as_any_other() {
    for name in ["my ws", "m\u{e4}ki+1"] {
        let laid = Laid::with(RULES[3].0, name, "acre");
        for (cwd, command) in [
            ("bran", "rm -rf \"WS\""),
            ("bran", "rm -rf \"WS\"/ac*"),
            ("bran", "cd \"WS\" && rm -rf acre"),
            ("", "rm -rf acr?/src"),
            ("", "rm -rf ."),
        ] {
            assert!(laid.runs(cwd, command), "{name}: {command:?} in `{cwd}`");
        }
        for command in ["ls bran", "rm -rf \"WS\"/bran", "rm -rf \"WS/bran\"", "rm -rf br*"] {
            assert!(!laid.runs("", command), "{name}: {command:?}");
        }
    }
}

// Mutation that fails it: the way to the repository taken from its resolved place alone.
#[test]
fn a_repository_that_is_a_link_in_the_workspace_is_reached_by_its_own_name() {
    let laid = Laid::under(RULES[3].0);
    let away = tempfile::tempdir().unwrap();
    std::fs::remove_dir_all(laid.root().join("acre")).unwrap();
    std::fs::create_dir(away.path().join("src")).unwrap();
    symlink(away.path(), laid.root().join("acre")).unwrap();
    for command in [
        "rm -rf ac*/src",
        "rm -rf ac\"\"re",
        "rm -rf {acre,x}",
        "rm -rf .",
        "rm -rf acre",
    ] {
        assert!(laid.runs("", command), "{command:?}");
    }
    let named = format!("rm -rf {}/sr*", away.path().display());
    assert!(laid.runs("", &named), "{named}");
    assert!(!laid.runs("", "rm -rf br*"));
}

// Mutation that fails it: a place that a tool searches read only where it lies below the repository.
#[test]
fn a_search_from_above_the_repository_lands_in_it_for_a_row_that_blocks() {
    for (laid, refuses) in both() {
        for (field, path, lands) in [
            ("path", laid.root().to_path_buf(), refuses),
            ("path", laid.root().join("bran"), false),
            ("path", laid.root().join("acre"), true),
        ] {
            let input = serde_json::json!({ field: path });
            assert_eq!(
                laid.lands(&laid.root().join("bran"), &input),
                lands,
                "{path:?}"
            );
        }
    }
}
