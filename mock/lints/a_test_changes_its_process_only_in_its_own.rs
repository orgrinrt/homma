//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `a-test-changes-its-process-only-in-its-own`: no test writes a state of its process that the
//! other tests of its binary can see, the environment, the current directory or the panic hook,
//! but through the `OwnProcess` that `homma_fixture::own_process` gives it in a process of its own.
//!
//! It reads the test code of every crate under `crates/`: a file with a directory named `tests` on
//! its path, a file named `tests.rs` or ending in `_tests.rs`, and every module marked
//! `#[cfg(test)]` in any other file. There it refuses a call of `set_var`, `remove_var` or
//! `set_current_dir` of `std::env`, and of `set_hook` or `take_hook` of `std::panic`, by its path
//! or by its bare name. A method call, `own.set_var(..)`, is no such call. A binary that holds one
//! test is test code like the rest. Production code that changes such a state when a test calls it
//! is not read.

use std::path::Path;

use mockspace::tree_sitter::Node;
use mockspace::{Entry, Lint, LintError, RepoContext, RepoLint, Severity, View};

pub fn repo_lint() -> Box<dyn RepoLint> {
    Box::new(ATestChangesItsProcessOnlyInItsOwn)
}

const NAME: &str = "a-test-changes-its-process-only-in-its-own";

/// The calls refused, each as the module it belongs to and its name.
const WRITES: &[(&str, &str)] = &[
    ("env", "set_var"),
    ("env", "remove_var"),
    ("env", "set_current_dir"),
    ("panic", "set_hook"),
    ("panic", "take_hook"),
];

struct ATestChangesItsProcessOnlyInItsOwn;

impl Lint for ATestChangesItsProcessOnlyInItsOwn {
    fn name(&self) -> &'static str {
        NAME
    }

    fn default_severity(&self) -> Severity {
        Severity::HARD_ERROR
    }
}

/// Whether a file at `rel`, relative to its crate, is test code in whole.
fn is_test_file(rel: &Path) -> bool {
    let name = rel
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    rel.components().any(|c| c.as_os_str() == "tests")
        || name == "tests.rs"
        || name.ends_with("_tests.rs")
}

/// The write a call names, where the function it calls is one of [`WRITES`].
fn refused(function: &str) -> Option<&'static (&'static str, &'static str)> {
    let mut segments = function.rsplit("::").map(str::trim);
    let name = segments.next()?;
    let module = segments.next();
    WRITES
        .iter()
        .find(|(m, n)| *n == name && module.is_none_or(|g| g == *m))
}

/// Whether `node` sits in a module marked `#[cfg(test)]`.
fn in_a_test_module(node: Node<'_>, text: &str) -> bool {
    let mut up = node.parent();
    while let Some(item) = up {
        if item.kind() == "mod_item" {
            let mut before = item.prev_sibling();
            while let Some(attribute) = before.filter(|b| b.kind() == "attribute_item") {
                let said = attribute.utf8_text(text.as_bytes()).unwrap_or_default();
                if said.replace(' ', "").contains("cfg(test)") {
                    return true;
                }
                before = attribute.prev_sibling();
            }
        }
        up = item.parent();
    }
    false
}

/// Every refused call in the test code of one file, with the line it is on and what it calls.
pub fn findings(rel: &Path, text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let Some(tree) = mockspace::make_parser().parse(text, None) else {
        return out;
    };
    let whole = is_test_file(rel);
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        if node.kind() == "call_expression" {
            let function = node
                .child_by_field_name("function")
                .filter(|f| matches!(f.kind(), "identifier" | "scoped_identifier"));
            if let Some(function) = function {
                let called = function.utf8_text(text.as_bytes()).unwrap_or_default();
                if let Some((module, name)) = refused(called) {
                    if whole || in_a_test_module(node, text) {
                        out.push((
                            node.start_position().row + 1,
                            format!("std::{module}::{name}"),
                        ));
                    }
                }
            }
        }
        if cursor.goto_first_child() {
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                return out;
            }
        }
    }
}

fn check(view: &View, crates: &Path) -> Vec<LintError> {
    let mut out = Vec::new();
    let Some(listing) = view.list(crates) else {
        return out;
    };
    let mut dirs: Vec<String> = listing
        .entries()
        .iter()
        .filter(|e| Entry::is_dir(e))
        .map(|e| e.name().to_string())
        .collect();
    dirs.sort();
    for krate in dirs {
        let dir = crates.join(&krate);
        let mut files = view.walk(&dir, |path, entry| {
            if Entry::is_dir(entry) {
                entry.name() == "target"
            } else {
                !path.extension().is_some_and(|e| e == "rs")
            }
        });
        files.sort();
        for path in files {
            let Some(text) = view.text(&path) else {
                continue;
            };
            let rel = path
                .strip_prefix(&dir)
                .or_else(|_| path.strip_prefix(view.root().join(&dir)))
                .unwrap_or(&path)
                .to_owned();
            let shown = format!("crates/{krate}/{}", rel.display());
            for (line, call) in findings(&rel, text) {
                let mut e = LintError::error(
                    krate.clone(),
                    line,
                    NAME,
                    format!(
                        "`{shown}` calls `{call}` in test code, which changes what every test of \
                         its binary sees: take `let Some(own) = homma_fixture::own_process() else \
                         {{ return; }};` at the head of the test and make the change through `own`"
                    ),
                );
                e.path = Some(shown.clone());
                out.push(e);
            }
        }
    }
    out
}

impl RepoLint for ATestChangesItsProcessOnlyInItsOwn {
    fn check_repo(&self, ctx: &RepoContext) -> Vec<LintError> {
        check(ctx.view(), &ctx.mock_dir.join("crates"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY_WRITE: &str = "fn t() {\n    std::env::set_var(\"A\", \"1\");\n    \
                               std::env::remove_var(\"A\");\n    \
                               std::env::set_current_dir(\"/\").unwrap();\n    \
                               std::panic::set_hook(Box::new(|_| {}));\n    \
                               let _ = std::panic::take_hook();\n    \
                               unsafe { env::set_var(\"A\", \"1\") };\n    set_var(\"A\", \"1\");\n}\n";

    #[test]
    fn every_write_in_a_test_file_is_refused_by_its_path_or_its_bare_name() {
        let found = findings(Path::new("tests/a.rs"), EVERY_WRITE);
        let lines: Vec<usize> = found.iter().map(|(l, _)| *l).collect();
        assert_eq!(lines, [2, 3, 4, 5, 6, 7, 8], "{found:?}");
        assert_eq!(found[0].1, "std::env::set_var");
        assert_eq!(found[3].1, "std::panic::set_hook");
    }

    #[test]
    fn each_kind_of_test_file_is_test_code_and_a_production_file_is_not() {
        for test in [
            "tests/a.rs",
            "src/cmd/tests.rs",
            "src/git_tests.rs",
            "src/cmd/answers/tests/mod.rs",
        ] {
            assert_eq!(findings(Path::new(test), EVERY_WRITE).len(), 7, "{test}");
        }
        assert!(findings(Path::new("src/panicked.rs"), EVERY_WRITE).is_empty());
    }

    #[test]
    fn a_write_in_a_test_module_is_refused_and_one_beside_it_is_not() {
        let text = "fn install() {\n    std::panic::set_hook(Box::new(|_| {}));\n}\n\n\
                    #[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {\n        \
                    std::env::set_var(\"A\", \"1\");\n    }\n}\n";
        let found = findings(Path::new("src/lib.rs"), text);
        assert_eq!(found, [(9, "std::env::set_var".to_string())]);
    }

    #[test]
    fn a_write_through_the_test_s_own_process_and_a_read_pass() {
        let text = "#[test]\nfn t() {\n    let Some(own) = homma_fixture::own_process() else {\n        \
                    return;\n    };\n    own.set_var(\"A\", \"1\");\n    own.remove_var(\"A\");\n    \
                    let _ = own.take_panic_hook();\n    let _ = std::env::var(\"A\");\n}\n";
        assert!(findings(Path::new("tests/a.rs"), text).is_empty());
    }

    #[test]
    fn a_crate_s_test_code_is_found_on_disk_and_its_production_code_is_left() {
        let d = std::env::temp_dir().join(format!("{NAME}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let write = |rel: &str, text: &str| {
            let p = d.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        };
        let bad = "fn t() {\n    std::env::set_var(\"A\", \"1\");\n}\n";
        write("crates/a/tests/one.rs", bad);
        write("crates/a/src/x_tests.rs", bad);
        write("crates/a/src/lib.rs", bad);
        write("crates/a/target/debug/tests/built.rs", bad);
        write("crates/b/src/tests.rs", "fn t() {}\n");
        let found = check(&mockspace::Reading::new(&d).view(), &d.join("crates"));
        let _ = std::fs::remove_dir_all(&d);
        let paths: Vec<&str> = found.iter().filter_map(|e| e.path.as_deref()).collect();
        assert_eq!(
            paths,
            ["crates/a/src/x_tests.rs", "crates/a/tests/one.rs"],
            "{found:?}"
        );
    }
}
