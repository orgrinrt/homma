//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `a-test-changes-its-process-only-in-its-own`: no test writes a state of its process that the
//! other tests of its binary can see, the environment, the current directory or the panic hook,
//! but through the `OwnProcess` that `homma_fixture::own_process` gives it in a process of its own.
//!
//! It reads the test code of every crate under `crates/`:
//! - a file with a directory named `tests` on its path, or named `tests.rs` or `*_tests.rs`;
//! - every item gated on a `cfg` that holds `test`, an inline module among them, whatever comments
//!   or other attributes stand between the gate and the item;
//! - every file a module declaration in test code reaches, `#[path]` or not, whatever its name,
//!   and the files those reach in turn.
//!
//! There it refuses the path of `set_var`, `remove_var` or `set_current_dir` of `std::env`, and of
//! `set_hook` or `take_hook` of `std::panic`, called or bound; a call of one of those names bare;
//! and a `use` that brings one in, renamed or by a glob. A method call, `own.set_var(..)`, is none
//! of these. A binary that holds one test is test code like the rest. Production code that changes
//! such a state when a test calls it is not read.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use mockspace::tree_sitter::Node;
use mockspace::{Entry, Lint, LintError, RepoContext, RepoLint, Severity, View};

pub fn repo_lint() -> Box<dyn RepoLint> {
    Box::new(ATestChangesItsProcessOnlyInItsOwn)
}

const NAME: &str = "a-test-changes-its-process-only-in-its-own";

/// The writes refused, each as the module it belongs to and its name.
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

/// Whether a file at `rel`, relative to its crate, is test code by its name alone.
fn is_test_file(rel: &Path) -> bool {
    let name = rel
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    rel.components().any(|c| c.as_os_str() == "tests")
        || name == "tests.rs"
        || name.ends_with("_tests.rs")
}

/// The words of `text`, split at everything that cannot be part of a name.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
}

/// Whether an attribute's text gates what follows on a `cfg` that holds `test`.
fn gates_on_test(attribute: &str) -> bool {
    let squeezed: String = attribute.chars().filter(|c| !c.is_whitespace()).collect();
    squeezed.starts_with("#[cfg(")
        && !squeezed.contains("not(test)")
        && words(&squeezed).any(|w| w == "test")
}

/// The attributes and comments right before `item`, back to the item before it.
fn preceding_attributes<'t>(item: Node<'t>, text: &'t str) -> Vec<&'t str> {
    let mut out = Vec::new();
    let mut before = item.prev_sibling();
    while let Some(b) = before {
        match b.kind() {
            "attribute_item" => out.push(b.utf8_text(text.as_bytes()).unwrap_or_default()),
            "line_comment" | "block_comment" => {},
            _ => break,
        }
        before = b.prev_sibling();
    }
    out
}

/// Whether `item` is gated on a `cfg` that holds `test`.
fn gated(item: Node<'_>, text: &str) -> bool {
    preceding_attributes(item, text)
        .into_iter()
        .any(gates_on_test)
}

/// Whether `node`, or an item it sits in, is gated on a `cfg` that holds `test`.
fn in_test_code(node: Node<'_>, text: &str) -> bool {
    let mut at = Some(node);
    while let Some(item) = at {
        if gated(item, text) {
            return true;
        }
        at = item.parent();
    }
    false
}

/// The write a path names, where it ends in one of [`WRITES`] with its module before it.
fn path_write(path: &str) -> Option<&'static (&'static str, &'static str)> {
    let path = path.split("::<").next().unwrap_or(path);
    let mut segments = path.rsplit("::").map(str::trim);
    let name = segments.next()?;
    let module = segments.next()?;
    WRITES.iter().find(|(m, n)| *n == name && *m == module)
}

/// The write a bare name is.
fn bare_write(name: &str) -> Option<&'static (&'static str, &'static str)> {
    WRITES.iter().find(|(_, n)| *n == name)
}

/// The write a `use` brings in, by name, renamed or by a glob of its module.
fn use_write(text: &str) -> Option<&'static (&'static str, &'static str)> {
    let squeezed: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let ws: Vec<&str> = words(text).collect();
    WRITES.iter().find(|(m, n)| {
        ws.contains(m)
            && (ws.contains(n)
                || squeezed.contains(&format!("{m}::*"))
                || squeezed.contains(&format!("{m}::{{*")))
    })
}

/// What one file of a crate holds for the lint: each refused write in its test code, with its line
/// and what it names, and each file its test code declares as a module, as the paths it may be at.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Scan {
    pub writes:   Vec<(usize, String)>,
    pub declares: Vec<Vec<PathBuf>>,
    /// Whether the file could not be read whole: the parser gave up on it or found a syntax error.
    pub unread:   bool,
}

/// The directory the modules a file declares sit in, relative to the crate.
fn module_dir(rel: &Path) -> PathBuf {
    let dir = rel.parent().unwrap_or(Path::new("")).to_path_buf();
    let name = rel
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if matches!(name.as_str(), "lib.rs" | "main.rs" | "mod.rs") {
        dir
    } else {
        dir.join(rel.file_stem().unwrap_or_default())
    }
}

/// The paths the module `item` declares may be at, `#[path]` first.
fn declared_at(item: Node<'_>, text: &str, rel: &Path) -> Vec<PathBuf> {
    let name = item
        .child_by_field_name("name")
        .and_then(|n| n.utf8_text(text.as_bytes()).ok())
        .unwrap_or_default();
    for attribute in preceding_attributes(item, text) {
        let squeezed: String = attribute.chars().filter(|c| !c.is_whitespace()).collect();
        if let Some(rest) = squeezed.strip_prefix("#[path=\"") {
            let to = rest.trim_end_matches("\"]");
            return vec![rel.parent().unwrap_or(Path::new("")).join(to)];
        }
    }
    let mut dir = module_dir(rel);
    let mut inline = Vec::new();
    let mut up = item.parent();
    while let Some(parent) = up {
        if parent.kind() == "mod_item" {
            if let Some(n) = parent
                .child_by_field_name("name")
                .and_then(|n| n.utf8_text(text.as_bytes()).ok())
            {
                inline.push(n.to_string());
            }
        }
        up = parent.parent();
    }
    for n in inline.iter().rev() {
        dir = dir.join(n);
    }
    vec![dir.join(format!("{name}.rs")), dir.join(name).join("mod.rs")]
}

/// What the file at `rel` holds for the lint; `whole` where all of it is test code.
pub fn scan(rel: &Path, text: &str, whole: bool) -> Scan {
    let mut out = Scan::default();
    let Some(tree) = mockspace::make_parser().parse(text, None) else {
        return out;
    };
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        let named = match node.kind() {
            "scoped_identifier" => {
                let inside_a_longer_path = node
                    .parent()
                    .is_some_and(|p| p.kind() == "scoped_identifier");
                let in_a_use = {
                    let mut up = node.parent();
                    let mut found = false;
                    while let Some(p) = up {
                        if p.kind() == "use_declaration" {
                            found = true;
                            break;
                        }
                        up = p.parent();
                    }
                    found
                };
                if inside_a_longer_path || in_a_use {
                    None
                } else {
                    path_write(node.utf8_text(text.as_bytes()).unwrap_or_default())
                }
            },
            "call_expression" => {
                node.child_by_field_name("function")
                    .filter(|f| f.kind() == "identifier")
                    .and_then(|f| f.utf8_text(text.as_bytes()).ok())
                    .and_then(bare_write)
            },
            "use_declaration" => use_write(node.utf8_text(text.as_bytes()).unwrap_or_default()),
            _ => None,
        };
        let test_code = whole || in_test_code(node, text);
        if let Some((module, name)) = named {
            if test_code {
                out.writes.push((
                    node.start_position().row + 1,
                    format!("std::{module}::{name}"),
                ));
            }
        }
        if node.kind() == "mod_item" && node.child_by_field_name("body").is_none() && test_code {
            out.declares.push(declared_at(node, text, rel));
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

/// The files of a crate that are test code in whole: those named so, and every file test code
/// declares as a module, to the end of the chain. `files` maps each file, relative to the crate,
/// to its text.
pub fn test_files(files: &[(PathBuf, &str)]) -> BTreeSet<PathBuf> {
    let known: BTreeSet<&PathBuf> = files.iter().map(|(p, _)| p).collect();
    let mut whole: BTreeSet<PathBuf> = files
        .iter()
        .filter(|(p, _)| is_test_file(p))
        .map(|(p, _)| p.clone())
        .collect();
    loop {
        let mut more = BTreeSet::new();
        for (rel, text) in files {
            for at in scan(rel, text, whole.contains(rel)).declares {
                if let Some(found) = at.into_iter().find(|p| known.contains(p)) {
                    if !whole.contains(&found) {
                        more.insert(found);
                    }
                }
            }
        }
        if more.is_empty() {
            return whole;
        }
        whole.extend(more);
    }
}

/// Every refused write in the test code of one crate, by file, relative to the crate.
pub fn crate_findings(files: &[(PathBuf, &str)]) -> Vec<(PathBuf, usize, String)> {
    let whole = test_files(files);
    let mut out = Vec::new();
    for (rel, text) in files {
        for (line, write) in scan(rel, text, whole.contains(rel)).writes {
            out.push((rel.clone(), line, write));
        }
    }
    out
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
        let mut paths = view.walk(&dir, |path, entry| {
            if Entry::is_dir(entry) {
                entry.name() == "target"
            } else {
                !path.extension().is_some_and(|e| e == "rs")
            }
        });
        paths.sort();
        let files: Vec<(PathBuf, &str)> = paths
            .iter()
            .filter_map(|path| {
                let text = view.text(path)?;
                let rel = path
                    .strip_prefix(&dir)
                    .or_else(|_| path.strip_prefix(view.root().join(&dir)))
                    .unwrap_or(path)
                    .to_owned();
                Some((rel, text))
            })
            .collect();
        for (rel, line, write) in crate_findings(&files) {
            let shown = format!("crates/{krate}/{}", rel.display());
            let mut e = LintError::error(
                krate.clone(),
                line,
                NAME,
                format!(
                    "`{shown}` names `{write}` in test code, which changes what every test of its \
                     binary sees: take `let Some(own) = homma_fixture::own_process() else {{ \
                     return; }};` at the head of the test and make the change through `own`"
                ),
            );
            e.path = Some(shown);
            out.push(e);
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

    fn writes(rel: &str, text: &str, whole: bool) -> Vec<usize> {
        scan(Path::new(rel), text, whole)
            .writes
            .into_iter()
            .map(|(l, _)| l)
            .collect()
    }

    const EVERY_WRITE: &str = "fn t() {\n    std::env::set_var(\"A\", \"1\");\n    \
                               std::env::remove_var(\"A\");\n    \
                               std::env::set_current_dir(\"/\").unwrap();\n    \
                               std::panic::set_hook(Box::new(|_| {}));\n    \
                               let _ = std::panic::take_hook();\n    \
                               unsafe { env::set_var(\"A\", \"1\") };\n    set_var(\"A\", \"1\");\n}\n";

    #[test]
    fn every_write_in_test_code_is_refused_by_its_path_or_its_bare_name() {
        assert_eq!(writes("tests/a.rs", EVERY_WRITE, true), [
            2, 3, 4, 5, 6, 7, 8
        ]);
        assert!(writes("src/panicked.rs", EVERY_WRITE, false).is_empty());
    }

    #[test]
    fn a_renamed_import_a_glob_and_a_bound_path_are_refused() {
        let text = "use std::env::set_var as put;\nuse std::panic::*;\n\
                    use std::env::{self, remove_var as r};\nfn t() {\n    \
                    let f = std::env::remove_var::<&str>;\n    f(\"A\");\n}\n";
        assert_eq!(writes("tests/a.rs", text, true), [1, 2, 3, 5]);
    }

    #[test]
    fn every_gate_that_holds_test_and_a_comment_after_it_are_read() {
        let text = "fn install() {\n    std::panic::set_hook(Box::new(|_| {}));\n}\n\n\
                    #[cfg(all(test, unix))]\n/// What the tests share.\nmod tests {\n    \
                    fn t() {\n        std::env::set_var(\"A\", \"1\");\n    }\n}\n\n\
                    #[cfg(test)]\nfn helper() {\n    std::env::remove_var(\"A\");\n}\n\n\
                    #[cfg(not(test))]\nfn shipped() {\n    std::env::remove_var(\"A\");\n}\n";
        assert_eq!(writes("src/lib.rs", text, false), [9, 15]);
    }

    #[test]
    fn a_write_through_the_test_s_own_process_and_a_read_pass() {
        let text = "use std::env;\n#[test]\nfn t() {\n    let Some(own) = \
                    homma_fixture::own_process() else {\n        return;\n    };\n    \
                    own.set_var(\"A\", \"1\");\n    own.remove_var(\"A\");\n    \
                    let _ = own.take_panic_hook();\n    let _ = env::var(\"A\");\n}\n";
        assert!(writes("tests/a.rs", text, true).is_empty());
    }

    #[test]
    fn a_file_test_code_declares_is_test_code_whatever_its_name() {
        let bad = "fn t() {\n    std::env::set_var(\"A\", \"1\");\n}\n";
        let files: Vec<(PathBuf, &str)> = vec![
            (
                "src/lib.rs".into(),
                "mod cmd;\n#[cfg(test)]\n#[path = \"named_freely.rs\"]\nmod one;\n",
            ),
            (
                "src/cmd.rs".into(),
                "#[cfg(test)]\n// the fixtures\nmod fake;\n#[cfg(test)]\nmod nested {\n    mod deeper;\n}\n",
            ),
            ("src/cmd/fake.rs".into(), "mod inner;\n"),
            ("src/cmd/fake/inner.rs".into(), bad),
            ("src/cmd/nested/deeper/mod.rs".into(), bad),
            ("src/named_freely.rs".into(), bad),
            ("src/shipped.rs".into(), bad),
        ];
        let found: Vec<String> = crate_findings(&files)
            .into_iter()
            .map(|(p, l, _)| format!("{}:{l}", p.display()))
            .collect();
        assert_eq!(found, [
            "src/cmd/fake/inner.rs:2",
            "src/cmd/nested/deeper/mod.rs:2",
            "src/named_freely.rs:2",
        ]);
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
        write("crates/a/src/lib.rs", "#[cfg(test)]\nmod stub;\n");
        write("crates/a/src/stub.rs", bad);
        write("crates/a/src/shipped.rs", bad);
        write("crates/a/target/debug/tests/built.rs", bad);
        write("crates/b/src/tests.rs", "fn t() {}\n");
        let found = check(&mockspace::Reading::new(&d).view(), &d.join("crates"));
        let _ = std::fs::remove_dir_all(&d);
        let paths: Vec<&str> = found.iter().filter_map(|e| e.path.as_deref()).collect();
        assert_eq!(
            paths,
            ["crates/a/src/stub.rs", "crates/a/src/x_tests.rs", "crates/a/tests/one.rs"],
            "{found:?}"
        );
    }

    /// The cases whose lines found are not the lines wanted, each as a text saying so, so that a
    /// failing run shows every form that is missed and not only the first.
    fn wrong(rel: &str, whole: bool, cases: &[(&str, &[usize])]) -> Vec<String> {
        cases
            .iter()
            .filter_map(|(text, want)| {
                let got = writes(rel, text, whole);
                (got != *want).then(|| format!("{text:?}: found {got:?}, wanted {want:?}"))
            })
            .collect()
    }

    #[test]
    fn a_module_alias_of_a_write_s_module_is_followed() {
        let cases: &[(&str, &[usize])] = &[
            (
                "use std::env as e;\nfn t() {\n    e::set_var(\"A\", \"1\");\n}\n",
                &[3],
            ),
            (
                "use std::{env as e, panic};\nfn t() {\n    e::remove_var(\"A\");\n}\n",
                &[3],
            ),
            (
                "use std::env::{self as e};\nfn t() {\n    e::set_current_dir(\"/\").unwrap();\n}\n",
                &[3],
            ),
            (
                "use std::panic as p;\nfn t() {\n    let _ = p::take_hook();\n}\n",
                &[3],
            ),
            (
                "use std::panic as p;\nfn t() {\n    p::set_hook(Box::new(|_| {}));\n}\n",
                &[3],
            ),
            // The controls: a read through the alias, an alias of another module, an alias
            // never used for a write.
            (
                "use std::env as e;\nfn t() {\n    let _ = e::var(\"A\");\n}\n",
                &[],
            ),
            (
                "use std::path as e;\nfn t() {\n    e::set_var(\"A\", \"1\");\n}\n",
                &[],
            ),
            ("use std::env as e;\nfn t() {}\n", &[]),
        ];
        let wrong = wrong("tests/a.rs", true, cases);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_write_inside_a_macro_is_refused_by_its_tokens() {
        let cases: &[(&str, &[usize])] = &[
            (
                "macro_rules! put {\n    () => {\n        std::env::set_var(\"A\", \"1\")\n    };\n}\n",
                &[3],
            ),
            (
                "fn t() {\n    assert!(std::env::set_current_dir(\"/\").is_ok());\n}\n",
                &[2],
            ),
            (
                "fn t() {\n    assert_eq!(std::env::remove_var(\"A\"), ());\n}\n",
                &[2],
            ),
            (
                "fn t() {\n    assert!(matches!(std::panic::take_hook(), _));\n}\n",
                &[2],
            ),
            (
                "fn t() {\n    assert!(set_var(\"A\", \"1\") == ());\n}\n",
                &[2],
            ),
            (
                "use std::env as e;\nfn t() {\n    assert!(e::remove_var(\"A\") == ());\n}\n",
                &[3],
            ),
            (
                "fn t() {\n    assert!(apply(std::env::remove_var::<&str>));\n}\n",
                &[2],
            ),
            // The controls: a method after a dot, the text in a string, in a comment.
            (
                "fn t() {\n    assert!(own.set_var(\"A\", \"1\") == ());\n}\n",
                &[],
            ),
            (
                "fn t() {\n    assert!(msg == \"std::env::set_var(A)\");\n}\n",
                &[],
            ),
            (
                "fn t() {\n    assert!(true /* std::env::set_var(\"A\", \"1\") */);\n}\n",
                &[],
            ),
            (
                "fn t() {\n    assert!(true // std::env::set_var(\"A\", \"1\")\n    );\n}\n",
                &[],
            ),
            (
                "macro_rules! put {\n    () => {\n        own.remove_var(\"A\")\n    };\n}\n",
                &[],
            ),
        ];
        let wrong = wrong("tests/a.rs", true, cases);
        assert!(wrong.is_empty(), "{wrong:#?}");
        // The same macros in production code are not read.
        let shipped: Vec<_> = cases.iter().map(|(text, _)| (*text, &[][..])).collect();
        let wrong = self::wrong("src/shipped.rs", false, &shipped);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_use_group_with_self_or_a_name_and_a_glob_is_refused() {
        let cases: &[(&str, &[usize])] = &[
            ("use std::env::{self, *};\n", &[1]),
            ("use std::env::{var, *};\n", &[1]),
            ("use std::{env::{self, *}, panic};\n", &[1]),
            ("use std::panic::{*};\n", &[1]),
            ("use std::panic::{self, *};\n", &[1]),
            // The controls.
            ("use std::env::{self, var};\n", &[]),
            ("use std::env;\n", &[]),
            ("use std::panic::Location;\n", &[]),
            ("use std::{env, panic::{self, Location}};\n", &[]),
        ];
        let wrong = wrong("tests/a.rs", true, cases);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_gate_is_read_as_a_predicate() {
        let body = "fn helper() {\n    std::env::remove_var(\"A\");\n}\n";
        let mut wrong = Vec::new();
        for (gate, want) in [
            ("#[cfg(test)]", true),
            ("#[cfg( test )]", true),
            ("#[cfg(all(test, unix))]", true),
            ("#[cfg(all(unix, test))]", true),
            ("#[cfg(any(test, feature = \"x\"))]", true),
            ("#[cfg(not(not(test)))]", true),
            ("#![cfg(test)]", true),
            ("#[cfg(feature = \"test\")]", false),
            ("#[cfg(not(test))]", false),
            ("#[cfg(not(any(test, unix)))]", false),
            ("#[cfg(not(all(test, unix)))]", false),
            ("#[cfg(all(not(test), unix))]", false),
            ("#[cfg_attr(test, derive(Debug))]", false),
            ("#[cfg(unix)]", false),
        ] {
            let text = format!("{gate}\n{body}");
            let got = !writes("src/lib.rs", &text, false).is_empty();
            if got != want {
                wrong.push(format!("{gate}: read as test code {got}, wanted {want}"));
            }
        }
        // An inner gate on a module body gates what the module holds.
        let inline = "mod m {\n    #![cfg(test)]\n    fn h() {\n        std::env::remove_var(\"A\");\n    }\n}\n";
        if writes("src/lib.rs", inline, false) != [4] {
            wrong.push("an inner gate on a module body is not read as test code".to_string());
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// A directory of its own for the on-disk case `tag`, made empty.
    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("{NAME}-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn put(d: &Path, rel: &str, bytes: &[u8]) {
        let p = d.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, bytes).unwrap();
    }

    #[test]
    fn a_tree_with_no_crate_in_it_is_a_finding() {
        let absent = scratch("absent");
        let found = check(
            &mockspace::Reading::new(&absent).view(),
            &absent.join("crates"),
        );
        let empty = scratch("empty");
        std::fs::create_dir_all(empty.join("crates")).unwrap();
        let none = check(
            &mockspace::Reading::new(&empty).view(),
            &empty.join("crates"),
        );
        let _ = std::fs::remove_dir_all(&absent);
        let _ = std::fs::remove_dir_all(&empty);
        for found in [found, none] {
            assert_eq!(found.len(), 1, "{found:?}");
            assert!(found[0].message.contains("cannot say"), "{found:?}");
        }
    }

    #[test]
    fn a_file_that_cannot_be_read_is_a_finding() {
        let d = scratch("unreadable");
        put(&d, "crates/a/src/lib.rs", b"fn t() {}\n");
        put(&d, "crates/a/src/binary_tests.rs", &[
            0xFF, 0xFE, 0x00, 0x80,
        ]);
        let found = check(&mockspace::Reading::new(&d).view(), &d.join("crates"));
        let _ = std::fs::remove_dir_all(&d);
        let paths: Vec<&str> = found.iter().filter_map(|e| e.path.as_deref()).collect();
        assert_eq!(paths, ["crates/a/src/binary_tests.rs"], "{found:?}");
        assert!(found[0].message.contains("cannot say"), "{found:?}");
    }

    #[test]
    fn a_file_that_does_not_parse_is_a_finding() {
        let d = scratch("unparsed");
        put(&d, "crates/a/src/lib.rs", b"fn t() {}\n");
        put(
            &d,
            "crates/a/src/broken_tests.rs",
            b"fn t( {\n    std::env::set_var(\"A\", \"1\");\n",
        );
        put(
            &d,
            "crates/a/src/shipped.rs",
            b"macro_rules! m {\n    () => {\n",
        );
        let found = check(&mockspace::Reading::new(&d).view(), &d.join("crates"));
        let _ = std::fs::remove_dir_all(&d);
        let mut paths: Vec<&str> = found.iter().filter_map(|e| e.path.as_deref()).collect();
        paths.sort();
        assert_eq!(
            paths,
            ["crates/a/src/broken_tests.rs", "crates/a/src/shipped.rs"],
            "{found:?}"
        );
        assert!(
            found.iter().all(|e| e.message.contains("cannot say")),
            "{found:?}"
        );
        let parsed = scan(Path::new("src/ok.rs"), "fn t() {}\n", false);
        assert!(!parsed.unread, "{parsed:?}");
        assert!(scan(Path::new("src/bad.rs"), "fn t( {\n", false).unread);
    }

    #[test]
    fn a_bare_call_is_refused_and_its_finding_names_the_rename() {
        let d = scratch("rename");
        put(
            &d,
            "crates/a/src/own_tests.rs",
            b"fn set_var(_: &str, _: &str) {}\nfn t() {\n    set_var(\"A\", \"1\");\n}\n",
        );
        put(
            &d,
            "crates/a/src/method_tests.rs",
            b"struct S;\nimpl S {\n    fn set_var(&self) {}\n}\nfn t(s: S) {\n    s.set_var();\n}\n",
        );
        let found = check(&mockspace::Reading::new(&d).view(), &d.join("crates"));
        let _ = std::fs::remove_dir_all(&d);
        let paths: Vec<&str> = found.iter().filter_map(|e| e.path.as_deref()).collect();
        assert_eq!(paths, ["crates/a/src/own_tests.rs"], "{found:?}");
        assert!(found[0].message.contains("own_process"), "{found:?}");
        assert!(found[0].message.contains("rename"), "{found:?}");
    }
}
