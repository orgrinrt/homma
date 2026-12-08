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

use std::collections::{BTreeMap, BTreeSet};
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

/// Whether the text of a `cfg` predicate, past its opening parenthesis, holds `test` as an atom
/// under no `not`. A name-value pair such as `feature = "test"` is none: its string is skipped.
fn holds_test(predicate: &str) -> bool {
    let bytes = predicate.as_bytes();
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    // The polarity of each call the scan is inside; `not` flips it.
    let mut inside = vec![true];
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            i += 1;
            while i < bytes.len() && bytes[i] != b'"' {
                i += if bytes[i] == b'\\' { 2 } else { 1 };
            }
            i += 1;
        } else if b == b')' {
            inside.pop();
            i += 1;
        } else if is_word(b) {
            let start = i;
            while i < bytes.len() && is_word(bytes[i]) {
                i += 1;
            }
            let word = &predicate[start .. i];
            let here = inside.last().copied().unwrap_or(true);
            match bytes.get(i) {
                Some(b'(') => {
                    inside.push(if word == "not" { !here } else { here });
                    i += 1;
                },
                Some(b'=') => i += 1,
                _ if word == "test" && here => return true,
                _ => {},
            }
        } else {
            i += 1;
        }
    }
    false
}

/// Whether an attribute's text, outer or inner, gates what it sits on on a `cfg` that holds `test`.
fn gates_on_test(attribute: &str) -> bool {
    let squeezed: String = attribute.chars().filter(|c| !c.is_whitespace()).collect();
    squeezed
        .strip_prefix("#![")
        .or_else(|| squeezed.strip_prefix("#["))
        .and_then(|rest| rest.strip_prefix("cfg("))
        .is_some_and(holds_test)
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

/// Whether `node`, a file or a body, carries an inner attribute that gates it on a `cfg` that
/// holds `test`.
fn gated_inside(node: Node<'_>, text: &str) -> bool {
    matches!(node.kind(), "source_file" | "declaration_list" | "block") && {
        let mut cursor = node.walk();
        node.children(&mut cursor).any(|child| {
            child.kind() == "inner_attribute_item"
                && gates_on_test(child.utf8_text(text.as_bytes()).unwrap_or_default())
        })
    }
}

/// Whether `node`, or an item it sits in, is gated on a `cfg` that holds `test`.
fn in_test_code(node: Node<'_>, text: &str) -> bool {
    let mut at = Some(node);
    while let Some(item) = at {
        if gated(item, text) || gated_inside(item, text) {
            return true;
        }
        at = item.parent();
    }
    false
}

/// The modules a name stands for where the files of a crate give it to `std::env` or `std::panic` by
/// a `use`: a name given to both stands for both.
type Aliases = BTreeMap<String, BTreeSet<&'static str>>;

/// The write a path names, where it ends in one of [`WRITES`] with its module before it, the
/// module spelled by its name or by one a `use` gave it, of any it was given.
fn path_write(
    segments: &[String],
    aliases: &Aliases,
) -> Option<&'static (&'static str, &'static str)> {
    let [.., module, name] = segments else {
        return None;
    };
    let stands_for: Vec<&str> = match aliases.get(module.as_str()) {
        Some(modules) => modules.iter().copied().collect(),
        None => vec![module.as_str()],
    };
    WRITES
        .iter()
        .find(|(m, n)| *n == name.as_str() && stands_for.contains(m))
}

/// An identifier as the name it spells: a raw identifier without its `r#`.
fn ident_name(text: &str) -> &str {
    let text = text.trim();
    text.strip_prefix("r#").unwrap_or(text)
}

/// The name a call's function is where it is a plain name, with a turbofish or in parentheses.
fn called_name<'t>(function: Node<'t>, text: &'t str) -> Option<&'t str> {
    match function.kind() {
        "identifier" => function.utf8_text(text.as_bytes()).ok().map(ident_name),
        "generic_function" => called_name(function.child_by_field_name("function")?, text),
        "parenthesized_expression" => {
            let mut cursor = function.walk();
            let inner = function
                .named_children(&mut cursor)
                .find(|c| !c.kind().ends_with("comment"))?;
            called_name(inner, text)
        },
        _ => None,
    }
}

/// The write a bare name is.
fn bare_write(name: &str) -> Option<&'static (&'static str, &'static str)> {
    WRITES.iter().find(|(_, n)| *n == name)
}

/// One name a `use` brings in: the path it names, what it is renamed to, and whether it is a glob.
struct Imported {
    path:  Vec<String>,
    alias: Option<String>,
    glob:  bool,
}

/// The segments of the path `node` spells, by its identifiers: a comment inside the path is none
/// of them, and a raw identifier is the name it spells.
fn segments(node: Node<'_>, text: &str) -> Vec<String> {
    if node.kind() == "scoped_identifier" {
        let mut out = node
            .child_by_field_name("path")
            .map(|p| segments(p, text))
            .unwrap_or_default();
        if let Some(name) = node.child_by_field_name("name") {
            out.extend(segments(name, text));
        }
        return out;
    }
    let spelled = node.utf8_text(text.as_bytes()).unwrap_or_default();
    match ident_name(spelled) {
        "" => Vec::new(),
        name => vec![name.to_string()],
    }
}

/// `path` without a closing `self`, which names the module before it.
fn without_self(mut path: Vec<String>) -> Vec<String> {
    if path.last().is_some_and(|s| s == "self") {
        path.pop();
    }
    path
}

/// Every name the `use` tree at `node` brings in, whatever its groups, below `prefix`.
fn flatten(node: Node<'_>, text: &str, prefix: &[String], out: &mut Vec<Imported>) {
    let below = |n: Node<'_>| {
        let mut path = prefix.to_vec();
        path.extend(segments(n, text));
        path
    };
    match node.kind() {
        "use_declaration" => {
            if let Some(argument) = node.child_by_field_name("argument") {
                flatten(argument, text, prefix, out);
            }
        },
        "scoped_use_list" => {
            let inner = node
                .child_by_field_name("path")
                .map_or_else(|| prefix.to_vec(), below);
            if let Some(list) = node.child_by_field_name("list") {
                flatten(list, text, &inner, out);
            }
        },
        "use_list" => {
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                flatten(child, text, prefix, out);
            }
        },
        "use_as_clause" => {
            let path = node
                .child_by_field_name("path")
                .map_or_else(|| prefix.to_vec(), below);
            let alias = node
                .child_by_field_name("alias")
                .and_then(|a| a.utf8_text(text.as_bytes()).ok())
                .map(str::to_string);
            out.push(Imported {
                path: without_self(path),
                alias,
                glob: false,
            });
        },
        "use_wildcard" => {
            let mut path = prefix.to_vec();
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                path.extend(segments(child, text));
            }
            out.push(Imported {
                path:  without_self(path),
                alias: None,
                glob:  true,
            });
        },
        _ => {
            out.push(Imported {
                path:  without_self(below(node)),
                alias: None,
                glob:  false,
            })
        },
    }
}

/// What the first write a `use` brings in is, by name, renamed, or by a glob of its module.
fn use_refusal(imported: &[Imported]) -> Option<String> {
    imported.iter().find_map(|i| {
        let name = i.path.last()?;
        if i.glob {
            let write = WRITES.iter().find(|w| w.0 == name.as_str())?;
            return Some(format!("brings in `std::{}::*`", write.0));
        }
        let module = i.path.len().checked_sub(2).and_then(|at| i.path.get(at));
        let named = module.and_then(|module| {
            WRITES
                .iter()
                .find(|w| w.0 == module.as_str() && w.1 == name.as_str())
        });
        if let Some(write) = named {
            return Some(format!("brings in `std::{}::{}`", write.0, write.1));
        }
        // A write's name given another name by an import, whatever module it comes through.
        let write = WRITES.iter().find(|w| w.1 == name.as_str())?;
        i.alias
            .as_ref()
            .map(|_| format!("brings in `{}` under another name", write.1))
    })
}

/// The names the imports give to `std::env` and `std::panic`, and those they give to such a name in
/// turn, resolved to a fixed point.
fn resolve(imported: &[Imported]) -> Aliases {
    let mut out = Aliases::new();
    loop {
        let mut changed = false;
        for i in imported.iter().filter(|i| !i.glob) {
            let (Some(alias), Some(name)) = (&i.alias, i.path.last()) else {
                continue;
            };
            let modules: BTreeSet<&'static str> = match WRITES.iter().find(|w| w.0 == name.as_str())
            {
                Some(write) => BTreeSet::from([write.0]),
                None => out.get(name.as_str()).cloned().unwrap_or_default(),
            };
            let known = out.entry(alias.clone()).or_default();
            for module in modules {
                changed |= known.insert(module);
            }
        }
        out.retain(|_, modules| !modules.is_empty());
        if !changed {
            return out;
        }
    }
}

/// The text of the leaf `i` of a token tree, or nothing past its ends.
fn leaf_text<'t>(all: &[Node<'_>], text: &'t str, i: usize) -> &'t str {
    all.get(i)
        .and_then(|l| l.utf8_text(text.as_bytes()).ok())
        .unwrap_or_default()
}

/// Where the leaf `at` sits in a `{..}` group of a `use` in a token tree, the leaf of the name
/// before the `{` that encloses it: the module the names of the group are of.
fn group_owner(all: &[Node<'_>], text: &str, at: usize) -> Option<usize> {
    let mut depth = 0_i32;
    let mut j = at;
    while j > 0 {
        j -= 1;
        match leaf_text(all, text, j) {
            "}" => depth += 1,
            "{" if depth > 0 => depth -= 1,
            "{" => {
                let owner = (0 .. j).rev().find(|k| leaf_text(all, text, *k) != "::")?;
                return (all[owner].kind() == "identifier").then_some(owner);
            },
            "use" | ";" => return None,
            _ => {},
        }
    }
    None
}

/// Every name the file at `tree` brings in under another name: by its `use` declarations, and by an
/// `X as Y` in the tokens of a macro.
fn imports_of(tree: Node<'_>, text: &str) -> Vec<Imported> {
    let mut uses = Vec::new();
    find_uses(tree, &mut uses);
    let mut out = Vec::new();
    for declaration in uses {
        flatten(declaration, text, &[], &mut out);
    }
    let mut trees = Vec::new();
    find_token_trees(tree, &mut trees);
    for token_tree in trees {
        let mut all = Vec::new();
        leaves(token_tree, &mut all);
        let word = |l: &Node<'_>| ident_name(l.utf8_text(text.as_bytes()).unwrap_or_default());
        // An `X as Y` is a name only between a `use` and its `;`: a cast is none.
        let mut in_use = false;
        for (at, leaf) in all.iter().enumerate() {
            match word(leaf) {
                "use" => in_use = true,
                ";" => in_use = false,
                "as" if in_use && at > 0 => {
                    // The name before the `as`, or for a `self` the module of the group it is in.
                    let from = match all.get(at - 1) {
                        Some(f) if f.kind() == "identifier" => Some(word(f).to_string()),
                        Some(f) if word(f) == "self" => {
                            group_owner(&all, text, at - 1).map(|k| word(&all[k]).to_string())
                        },
                        _ => None,
                    };
                    let to = all.get(at + 1).filter(|t| t.kind() == "identifier");
                    if let (Some(from), Some(to)) = (from, to) {
                        out.push(Imported {
                            path:  vec![from],
                            alias: Some(word(to).to_string()),
                            glob:  false,
                        });
                    }
                },
                _ => {},
            }
        }
    }
    out
}

/// The names the files of a crate give to `std::env` and `std::panic`, over every file of it.
pub fn crate_aliases(files: &[(PathBuf, &str)]) -> Aliases {
    let mut imported = Vec::new();
    for (_, text) in files {
        if let Some(tree) = mockspace::make_parser().parse(text, None) {
            imported.extend(imports_of(tree.root_node(), text));
        }
    }
    resolve(&imported)
}

/// Every outermost token tree at or below `node`.
fn find_token_trees<'t>(node: Node<'t>, out: &mut Vec<Node<'t>>) {
    if node.kind() == "token_tree" {
        out.push(node);
        return;
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        find_token_trees(child, out);
    }
}

/// Every `use` declaration at or below `node`.
fn find_uses<'t>(node: Node<'t>, out: &mut Vec<Node<'t>>) {
    if node.kind() == "use_declaration" {
        out.push(node);
        return;
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        find_uses(child, out);
    }
}

/// The leaves of a token tree, a literal as one and a comment none.
fn leaves<'t>(node: Node<'t>, out: &mut Vec<Node<'t>>) {
    let kind = node.kind();
    if kind.ends_with("comment") {
        return;
    }
    if node.child_count() == 0 || kind.ends_with("literal") {
        out.push(node);
        return;
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        leaves(child, out);
    }
}

/// The writes in the tokens of a macro's body or arguments, each with its line: a path ending in a
/// write, and a bare call of a write's name. A name after a dot is a method and none of these.
fn token_writes(tree: Node<'_>, text: &str, aliases: &Aliases) -> Vec<(usize, String)> {
    let mut all = Vec::new();
    leaves(tree, &mut all);
    let word = |i: usize| {
        all.get(i)
            .and_then(|l| l.utf8_text(text.as_bytes()).ok())
            .unwrap_or_default()
    };
    let mut out = Vec::new();
    // An import is read between a `use` and its `;`.
    let mut in_use = false;
    for (i, leaf) in all.iter().enumerate() {
        match word(i) {
            "use" => in_use = true,
            ";" => in_use = false,
            _ => {},
        }
        if in_use && !leaf.kind().ends_with("literal") && word(i).contains('*') {
            // A glob brings in every write of the module it is of, a group's or the path's.
            let owner = group_owner(&all, text, i).or_else(|| {
                (0 .. i)
                    .rev()
                    .find(|j| word(*j) != "::")
                    .filter(|j| all[*j].kind() == "identifier")
            });
            let module = owner.and_then(|k| {
                let name = ident_name(word(k));
                WRITES
                    .iter()
                    .find(|w| w.0 == name)
                    .map(|w| w.0)
                    .or_else(|| aliases.get(name).and_then(|m| m.iter().next().copied()))
            });
            if let Some(module) = module {
                out.push((
                    leaf.start_position().row + 1,
                    format!("brings in `std::{module}::*`"),
                ));
            }
            continue;
        }
        if leaf.kind() != "identifier" {
            continue;
        }
        let name = ident_name(word(i));
        let before = i.checked_sub(1).map_or("", word);
        // A call is the name before its arguments, with a turbofish between them, or in any
        // number of parentheses. A name followed by another path, or by a turbofish alone, is not.
        let mut after = i + 1;
        if word(after).starts_with("::") {
            // The `<` that opens a turbofish is in the token of the `::` or in the next one; the
            // angle brackets then close it, and a path that opens none is no turbofish.
            let mut depth = 0_i32;
            let mut opened = false;
            let mut at = after;
            while at < all.len() {
                if !all[at].kind().ends_with("literal") {
                    for c in word(at).chars() {
                        match c {
                            '<' => {
                                depth += 1;
                                opened = true;
                            },
                            '>' => depth -= 1,
                            _ => {},
                        }
                    }
                }
                at += 1;
                if (opened && depth <= 0) || (!opened && at > after + 1) {
                    break;
                }
            }
            if opened && depth <= 0 {
                after = at;
            }
        }
        // Only the parentheses that open a group around the name are closed before the arguments:
        // one that follows a name, a closing bracket or a `!` opens a call of something else.
        let mut open = 0;
        let mut k = i;
        while k > 0 && word(k - 1) == "(" {
            k -= 1;
            let opens_a_call = k > 0
                && (all[k - 1].kind() == "identifier"
                    || matches!(word(k - 1), ")" | "]" | ">" | "!"));
            if opens_a_call {
                break;
            }
            open += 1;
        }
        while open > 0 && word(after) == ")" {
            after += 1;
            open -= 1;
        }
        let called = word(after) == "(";
        let phrase = if before.ends_with("::") {
            i.checked_sub(2)
                .filter(|j| all[*j].kind() == "identifier")
                .and_then(|j| {
                    let path = [ident_name(word(j)).to_string(), name.to_string()];
                    path_write(&path, aliases)
                })
                .map(|(m, n)| format!("names `std::{m}::{n}`"))
        } else if before.ends_with('.') || before == "fn" || !called {
            None
        } else {
            bare_write(name).map(|(_, n)| format!("calls `{n}` bare"))
        };
        // A write's name given another name by an import, whatever module it comes through.
        let phrase = phrase.or_else(|| {
            (in_use && word(i + 1) == "as")
                .then(|| bare_write(name))
                .flatten()
                .map(|(_, n)| format!("brings in `{n}` under another name"))
        });
        if let Some(phrase) = phrase {
            out.push((leaf.start_position().row + 1, phrase));
        }
    }
    out
}

/// What one file of a crate holds for the lint: each refused write in its test code, with its line
/// and what it names, and each file its test code declares as a module, as the paths it may be at.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Scan {
    pub writes:   Vec<(usize, String)>,
    pub declares: Vec<Vec<PathBuf>>,
    /// Whether the file could not be read whole: the parser gave up on it, or returned a syntax
    /// error that holds the name of a write.
    pub unread:   bool,
    /// The line of that syntax error.
    pub error_at: usize,
}

/// The words the check reads to find a write, beside the names of the writes: the modules, a gate, a
/// module declaration and an import.
const READ_WORDS: [&str; 5] = ["env", "panic", "cfg", "mod", "use"];

/// Whether `held` has, as a word, the name of a write or a word the check reads to find one.
fn holds_a_read_word(held: &str) -> bool {
    held.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|w| READ_WORDS.contains(&w) || WRITES.iter().any(|(_, n)| *n == w))
}

/// The line of the first syntax error at or below `node` whose text holds a word the check reads to
/// find a write. The parser's grammar fails on some code that compiles, `&raw` taken of a variable
/// of that name for one, so an error that holds none of them hides nothing the check looks for and
/// is not a finding.
fn first_error(node: Node<'_>, text: &str) -> Option<usize> {
    if node.is_error() {
        let held = node.utf8_text(text.as_bytes()).unwrap_or_default();
        return holds_a_read_word(held).then(|| node.start_position().row + 1);
    }
    if !node.has_error() {
        return None;
    }
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .find_map(|child| first_error(child, text))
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
    scan_in(
        rel,
        text,
        whole,
        &crate_aliases(&[(rel.to_path_buf(), text)]),
    )
}

/// What the file at `rel` holds for the lint, the names of the environment and panic modules
/// being `aliases`, which a crate gathers over all its files.
pub fn scan_in(rel: &Path, text: &str, whole: bool, aliases: &Aliases) -> Scan {
    let mut out = Scan::default();
    let Some(tree) = mockspace::make_parser().parse(text, None) else {
        out.unread = true;
        return out;
    };
    let error_at = first_error(tree.root_node(), text);
    out.unread = error_at.is_some();
    out.error_at = error_at.unwrap_or(0);
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        let named: Option<String> = match node.kind() {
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
                    path_write(&segments(node, text), aliases)
                        .map(|(m, n)| format!("names `std::{m}::{n}`"))
                }
            },
            "call_expression" => {
                node.child_by_field_name("function")
                    .and_then(|f| called_name(f, text))
                    .and_then(bare_write)
                    .map(|(_, n)| format!("calls `{n}` bare"))
            },
            "use_declaration" => {
                let mut imported = Vec::new();
                flatten(node, text, &[], &mut imported);
                use_refusal(&imported)
            },
            _ => None,
        };
        let outermost_tokens =
            node.kind() == "token_tree" && node.parent().is_none_or(|p| p.kind() != "token_tree");
        let declares = node.kind() == "mod_item" && node.child_by_field_name("body").is_none();
        if named.is_some() || outermost_tokens || declares {
            let test_code = whole || in_test_code(node, text);
            if let (Some(phrase), true) = (named, test_code) {
                out.writes.push((node.start_position().row + 1, phrase));
            }
            if outermost_tokens && test_code {
                out.writes.extend(token_writes(node, text, aliases));
            }
            if declares && test_code {
                out.declares.push(declared_at(node, text, rel));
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

/// The files of a crate that are test code in whole: those named so, and every file test code
/// declares as a module, to the end of the chain. `files` maps each file, relative to the crate,
/// to its text.
pub fn test_files(files: &[(PathBuf, &str)]) -> BTreeSet<PathBuf> {
    let known: BTreeSet<&PathBuf> = files.iter().map(|(p, _)| p).collect();
    let aliases = crate_aliases(files);
    let mut whole: BTreeSet<PathBuf> = files
        .iter()
        .filter(|(p, _)| is_test_file(p))
        .map(|(p, _)| p.clone())
        .collect();
    loop {
        let mut more = BTreeSet::new();
        for (rel, text) in files {
            for at in scan_in(rel, text, whole.contains(rel), &aliases).declares {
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
    let aliases = crate_aliases(files);
    let mut out = Vec::new();
    for (rel, text) in files {
        for (line, write) in scan_in(rel, text, whole.contains(rel), &aliases).writes {
            out.push((rel.clone(), line, write));
        }
    }
    out
}

/// The files of a crate the check cannot read whole, relative to the crate, each with the line of
/// its error: the parser gave up on them or returned a syntax error that holds the name of a write,
/// so a write could sit where it did not look.
pub fn unread_files(files: &[(PathBuf, &str)]) -> Vec<(PathBuf, usize)> {
    files
        .iter()
        .filter_map(|(rel, text)| {
            let scanned = scan(rel, text, false);
            scanned
                .unread
                .then(|| (rel.clone(), scanned.error_at.max(1)))
        })
        .collect()
}

/// A finding of a check that could not judge what it was asked to, which is no pass.
fn unjudged(krate: &str, shown: Option<String>, what: &str) -> LintError {
    let mut e = LintError::error(
        krate.to_string(),
        1,
        NAME,
        format!(
            "{what}, so the check cannot say whether a test of it changes a state its binary shares"
        ),
    );
    e.path = shown;
    e
}

fn check(view: &View, crates: &Path) -> Vec<LintError> {
    let mut out = Vec::new();
    let mut dirs: Vec<String> = view
        .list(crates)
        .map(|listing| {
            listing
                .entries()
                .iter()
                .filter(|e| Entry::is_dir(e))
                .map(|e| e.name().to_string())
                .collect()
        })
        .unwrap_or_default();
    dirs.sort();
    if dirs.is_empty() {
        let shown = crates
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        out.push(unjudged(
            &shown,
            None,
            &format!("`{shown}` holds no crate, so the check read nothing"),
        ));
        return out;
    }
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
        let mut files: Vec<(PathBuf, &str)> = Vec::new();
        for path in &paths {
            let rel = path
                .strip_prefix(&dir)
                .or_else(|_| path.strip_prefix(view.root().join(&dir)))
                .unwrap_or(path)
                .to_owned();
            match view.text(path) {
                Some(text) => files.push((rel, text)),
                None => {
                    out.push(unjudged(
                        &krate,
                        Some(format!("crates/{krate}/{}", rel.display())),
                        &format!(
                            "`crates/{krate}/{}` could not be read as text",
                            rel.display()
                        ),
                    ))
                },
            }
        }
        for (rel, at) in unread_files(&files) {
            let mut e = unjudged(
                &krate,
                Some(format!("crates/{krate}/{}", rel.display())),
                &format!(
                    "`crates/{krate}/{}` does not parse at line {at}",
                    rel.display()
                ),
            );
            e.line = at;
            out.push(e);
        }
        for (rel, line, write) in crate_findings(&files) {
            let shown = format!("crates/{krate}/{}", rel.display());
            let rename = if write.starts_with("calls") || write.ends_with("under another name") {
                "; where it is a function of this file's own that shares the name, rename it"
            } else {
                ""
            };
            let mut e = LintError::error(
                krate.clone(),
                line,
                NAME,
                format!(
                    "`{shown}` {write} in test code, which changes what every test of its binary \
                     sees: take `let Some(own) = homma_fixture::own_process() else {{ return; }};` \
                     at the head of the test and make the change through `own`{rename}"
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
        let broken = b"fn t( {\n    std::env::set_var(\"A\", \"1\");\n";
        put(&d, "crates/a/src/broken_tests.rs", broken);
        put(&d, "crates/a/src/shipped.rs", broken);
        // The grammar fails on `&raw` of a variable so named, though the code compiles: an error
        // that holds no write's name is not a finding.
        put(
            &d,
            "crates/a/src/grammar_tests.rs",
            b"fn t() {\n    let raw = 1;\n    let _ = &raw;\n}\n",
        );
        let found = check(&mockspace::Reading::new(&d).view(), &d.join("crates"));
        let _ = std::fs::remove_dir_all(&d);
        let unparsed: Vec<_> = found
            .iter()
            .filter(|e| e.message.contains("does not parse"))
            .collect();
        let mut paths: Vec<&str> = unparsed.iter().filter_map(|e| e.path.as_deref()).collect();
        paths.sort();
        assert_eq!(
            paths,
            ["crates/a/src/broken_tests.rs", "crates/a/src/shipped.rs"],
            "{found:?}"
        );
        assert!(
            unparsed.iter().all(|e| e.message.contains("cannot say")),
            "{found:?}"
        );
        assert!(
            found
                .iter()
                .all(|e| e.path.as_deref() != Some("crates/a/src/grammar_tests.rs")),
            "{found:?}"
        );
        let parsed = scan(Path::new("src/ok.rs"), "fn t() {}\n", false);
        assert!(!parsed.unread, "{parsed:?}");
        assert!(
            scan(
                Path::new("src/bad.rs"),
                "fn t( {\n    set_hook(f);\n",
                false
            )
            .unread
        );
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

    #[test]
    fn a_spelling_of_a_path_is_read_by_its_identifiers() {
        let cases: &[(&str, &[usize])] = &[
            ("fn t() {\n    std::env::r#set_var(\"A\", \"1\");\n}\n", &[
                2,
            ]),
            ("fn t() {\n    r#set_var(\"A\", \"1\");\n}\n", &[2]),
            (
                "fn t() {\n    std::env:: /* c */ set_var(\"A\", \"1\");\n}\n",
                &[2],
            ),
            (
                "fn t() {\n    std::env::\n        // c\n        set_var(\"A\", \"1\");\n}\n",
                &[2],
            ),
            (
                "fn t() {\n    assert!(std::env::r#set_var(\"A\", \"1\") == ());\n}\n",
                &[2],
            ),
            (
                "fn t() {\n    assert!(std::env:: /* c */ set_var(\"A\", \"1\") == ());\n}\n",
                &[2],
            ),
            (
                "fn t() {\n    assert!(r#set_var(\"A\", \"1\") == ());\n}\n",
                &[2],
            ),
            // The controls: a read spelled the same way.
            ("fn t() {\n    let _ = std::env::r#var(\"A\");\n}\n", &[]),
            (
                "fn t() {\n    let _ = std::env:: /* c */ var(\"A\");\n}\n",
                &[],
            ),
        ];
        let wrong = wrong("tests/a.rs", true, cases);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn an_alias_of_an_alias_and_one_from_another_file_are_followed() {
        let user = "use crate::util::e;\nfn t() {\n    e::set_var(\"A\", \"1\");\n}\n";
        let through = "use crate::util::g;\nfn t() {\n    g::remove_var(\"A\");\n}\n";
        let read = "use crate::util::e;\nfn t() {\n    let _ = e::var(\"A\");\n}\n";
        let chain = "use std::env as e;\nuse e as f;\nfn t() {\n    f::set_var(\"A\", \"1\");\n}\n";
        let crates: &[(&str, &[(&str, &str)], &[&str])] = &[
            ("an alias of an alias", &[("src/a_tests.rs", chain)], &[
                "src/a_tests.rs:4",
            ]),
            (
                "an alias of an alias declared before the alias it renames",
                &[(
                    "src/a_tests.rs",
                    "use e as f;\nuse std::env as e;\nfn t() {\n    f::set_var(\"A\", \"1\");\n}\n",
                )],
                &["src/a_tests.rs:4"],
            ),
            (
                "an alias given in another file",
                &[("src/util.rs", "pub use std::env as e;\n"), ("src/a_tests.rs", user)],
                &["src/a_tests.rs:3"],
            ),
            (
                "an alias of an alias given in another file",
                &[
                    ("src/util.rs", "pub use std::env as e;\npub use e as g;\n"),
                    ("src/a_tests.rs", through),
                ],
                &["src/a_tests.rs:3"],
            ),
            // The controls: a read through the alias, and a crate with no alias at all.
            (
                "a read through the alias",
                &[("src/util.rs", "pub use std::env as e;\n"), ("src/a_tests.rs", read)],
                &[],
            ),
            (
                "a crate with no alias",
                &[("src/util.rs", "pub mod e;\n"), ("src/a_tests.rs", user)],
                &[],
            ),
        ];
        let mut wrong = Vec::new();
        for (what, files, want) in crates {
            let files: Vec<(PathBuf, &str)> =
                files.iter().map(|(p, t)| (PathBuf::from(p), *t)).collect();
            let got: Vec<String> = crate_findings(&files)
                .into_iter()
                .map(|(p, l, _)| format!("{}:{l}", p.display()))
                .collect();
            if got != *want {
                wrong.push(format!("{what}: found {got:?}, wanted {want:?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_bare_call_is_read_with_a_turbofish_or_in_parentheses() {
        let cases: &[(&str, &[usize])] = &[
            (
                "fn t() {\n    set_var::<&str, &str>(\"A\", \"1\");\n}\n",
                &[2],
            ),
            ("fn t() {\n    (set_var)(\"A\", \"1\");\n}\n", &[2]),
            ("fn t() {\n    ((set_var))(\"A\", \"1\");\n}\n", &[2]),
            (
                "fn t() {\n    assert_eq!(set_var::<&str, &str>(\"A\", \"1\"), ());\n}\n",
                &[2],
            ),
            (
                "fn t() {\n    assert_eq!((set_var)(\"A\", \"1\"), ());\n}\n",
                &[2],
            ),
            // The controls: a method call with a turbofish, in code and in tokens.
            (
                "fn t() {\n    own.set_var::<&str, &str>(\"A\", \"1\");\n}\n",
                &[],
            ),
            (
                "fn t() {\n    assert_eq!(own.set_var::<&str, &str>(\"A\", \"1\"), ());\n}\n",
                &[],
            ),
        ];
        let wrong = wrong("tests/a.rs", true, cases);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_function_defined_in_a_macro_body_is_no_call() {
        let cases: &[(&str, &[usize])] = &[
            (
                "macro_rules! m {\n    () => {\n        fn set_var(_: &str) {}\n    };\n}\n",
                &[],
            ),
            // The control: a call of it there.
            (
                "macro_rules! m {\n    () => {\n        set_var(\"A\")\n    };\n}\n",
                &[3],
            ),
        ];
        let wrong = wrong("tests/a.rs", true, cases);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn an_alias_declared_in_a_macro_body_is_followed() {
        let cases: &[(&str, &[usize])] = &[
            (
                "macro_rules! m {\n    () => {\n        use std::env as e;\n        unsafe { e::set_var(\"A\", \"1\") }\n    };\n}\n",
                &[4],
            ),
            // The control: an alias of another module.
            (
                "macro_rules! m {\n    () => {\n        use std::path as e;\n        e::set_var(\"A\", \"1\")\n    };\n}\n",
                &[],
            ),
        ];
        let wrong = wrong("tests/a.rs", true, cases);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_syntax_error_holding_a_word_the_check_reads_is_a_finding() {
        let broken = [
            "fn t( {\n    set_var\n",
            "fn t( {\n    remove_var\n",
            "fn t( {\n    set_current_dir\n",
            "fn t( {\n    set_hook\n",
            "fn t( {\n    take_hook\n",
            "fn t( {\n    env\n",
            "fn t( {\n    panic\n",
            "fn t( {\n    cfg\n",
            "fn t( {\n    mod\n",
            "fn t( {\n    use\n",
        ];
        let wrong: Vec<&str> = broken
            .iter()
            .copied()
            .filter(|text| !scan(Path::new("src/bad.rs"), text, false).unread)
            .collect();
        assert!(wrong.is_empty(), "read as a whole: {wrong:#?}");
    }

    #[test]
    fn a_syntax_error_of_the_borrow_of_raw_is_no_finding() {
        // The shapes of the four files whose only fault is a variable named `raw` borrowed.
        let valid = [
            "fn t(raw: u8) {\n    let unread = find_unread(&raw, keys.read());\n}\n",
            "fn t(raw: R) {\n    let work = match (raw.work, &raw.project) {\n        (Some(work), _) => work,\n        _ => 0,\n    };\n}\n",
            "fn t(raw: &str) {\n    let expires = Day::parse(&raw);\n}\n",
            "fn t(raw: &str) {\n    let err = stand_up(&ws(), &raw, \"pike\", &git).expect_err(\"x\");\n}\n",
        ];
        // Each is a real failure of the parser, so that the control is not vacuous.
        let not_failing: Vec<&str> = valid
            .iter()
            .copied()
            .filter(|text| {
                let tree = mockspace::make_parser().parse(text, None).unwrap();
                !tree.root_node().has_error()
            })
            .collect();
        assert!(not_failing.is_empty(), "the parser reads: {not_failing:#?}");
        let wrong: Vec<&str> = valid
            .iter()
            .copied()
            .filter(|text| scan(Path::new("src/ok.rs"), text, false).unread)
            .collect();
        assert!(wrong.is_empty(), "read as unread: {wrong:#?}");
    }

    /// The findings of a crate of these files, each as its file and line.
    fn crate_lines(files: &[(&str, &str)]) -> Vec<String> {
        let files: Vec<(PathBuf, &str)> =
            files.iter().map(|(p, t)| (PathBuf::from(p), *t)).collect();
        crate_findings(&files)
            .into_iter()
            .map(|(p, l, _)| format!("{}:{l}", p.display()))
            .collect()
    }

    #[test]
    fn a_name_given_to_both_modules_refuses_a_write_of_either() {
        let env_user = "use std::env as e;\nfn t() {\n    e::set_var(\"A\", \"1\");\n}\n";
        let panic_user = "use std::panic as e;\nfn t() {\n    e::set_hook(Box::new(|_| {}));\n}\n";
        let in_one_file = "mod a {\n    use std::env as e;\n    fn t() {\n        e::set_var(\"A\", \"1\");\n    }\n}\nmod b {\n    use std::panic as e;\n}\n";
        let crates: &[(&str, &[(&str, &str)], &[&str])] = &[
            (
                "the panic module given the name in another file",
                &[("src/a_tests.rs", env_user), ("src/util.rs", "pub use std::panic as e;\n")],
                &["src/a_tests.rs:3"],
            ),
            (
                "the environment given the name in another file",
                &[("src/a_tests.rs", panic_user), ("src/util.rs", "pub use std::env as e;\n")],
                &["src/a_tests.rs:3"],
            ),
            (
                "both given the name in one file",
                &[("src/a_tests.rs", in_one_file)],
                &["src/a_tests.rs:4"],
            ),
            // The control: the same name read, never written.
            (
                "a read through the shared name",
                &[
                    ("src/util.rs", "pub use std::panic as e;\n"),
                    (
                        "src/a_tests.rs",
                        "use std::env as e;\nfn t() {\n    let _ = e::var(\"A\");\n}\n",
                    ),
                ],
                &[],
            ),
        ];
        let mut wrong = Vec::new();
        for (what, files, want) in crates {
            let got = crate_lines(files);
            if got != *want {
                wrong.push(format!("{what}: found {got:?}, wanted {want:?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn an_as_that_is_no_import_gives_no_name() {
        let cast = "fn f() {\n    let _ = format!(\"{}\", env as Cfg);\n}\n";
        let user = "fn t() {\n    Cfg::set_var(1);\n}\n";
        let crates: &[(&str, &[(&str, &str)], &[&str])] = &[
            (
                "a cast in a macro's tokens in production code",
                &[("src/lib.rs", cast), ("src/a_tests.rs", user)],
                &[],
            ),
            // The control: the same text as an import in a macro body names the module.
            (
                "an import in a macro body",
                &[
                    (
                        "src/lib.rs",
                        "macro_rules! m {\n    () => {\n        use std::env as Cfg;\n    };\n}\n",
                    ),
                    ("src/a_tests.rs", user),
                ],
                &["src/a_tests.rs:2"],
            ),
        ];
        let mut wrong = Vec::new();
        for (what, files, want) in crates {
            let got = crate_lines(files);
            if got != *want {
                wrong.push(format!("{what}: found {got:?}, wanted {want:?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_bare_call_in_more_parentheses_or_with_a_comment_in_them_is_refused() {
        let cases: &[(&str, &[usize])] = &[
            (
                "fn t() {\n    assert!(unsafe { ((set_var))(\"A\", \"1\") } == ());\n}\n",
                &[2],
            ),
            ("fn t() {\n    assert_eq!(((set_hook))(f), ());\n}\n", &[2]),
            ("fn t() {\n    (/* c */ set_var)(\"A\", \"1\");\n}\n", &[2]),
            ("fn t() {\n    (set_var /* c */)(\"A\", \"1\");\n}\n", &[2]),
            // The control: a name in parentheses that is not called.
            ("fn t() {\n    assert!(apply((set_var)));\n}\n", &[]),
        ];
        let wrong = wrong("tests/a.rs", true, cases);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_name_followed_by_a_path_in_a_macro_is_no_call() {
        let cases: &[(&str, &[usize])] = &[
            (
                "fn t() {\n    assert!(apply(set_var::<&str, &str>));\n}\n",
                &[],
            ),
            ("fn t() {\n    assert!(set_hook::Kind::A == x);\n}\n", &[]),
            // The controls: the turbofish call, which is one, and the same bound name outside a macro.
            (
                "fn t() {\n    assert!(set_var::<&str, &str>(\"A\", \"1\") == ());\n}\n",
                &[2],
            ),
            ("fn t() {\n    apply(set_var::<&str, &str>);\n}\n", &[]),
        ];
        let wrong = wrong("tests/a.rs", true, cases);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_renamed_import_of_a_write_s_name_through_another_module_is_refused() {
        let cases: &[(&str, &[usize])] = &[
            (
                "mod tests {\n    use super::set_var as put;\n    fn t() {\n        put(\"A\", \"1\");\n    }\n}\n",
                &[2],
            ),
            ("use crate::util::{take_hook as th, var};\n", &[1]),
            // The controls: a rename of a name that is no write, and an import not renamed.
            ("use super::var as v;\n", &[]),
            ("use super::helper;\n", &[]),
        ];
        let wrong = wrong("tests/a.rs", true, cases);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn an_import_inside_a_macro_body_is_read_in_every_spelling() {
        let body = |inner: &str| {
            format!("macro_rules! m {{\n    () => {{\n        {inner}\n    }};\n}}\n")
        };
        let refused = [
            body("use std::env::{self as e};\n        e::set_var(\"A\", \"1\");"),
            body("use std::{path, env::{self as e}};\n        e::set_var(\"A\", \"1\");"),
            body("use super::set_var as put;"),
            body("use crate::util::{take_hook as th, var};"),
            body("use std::env::*;"),
            body("use std::env::{var, *};"),
            body("use std::panic::{self, *};"),
        ];
        let passed = [
            body("use std::env::{self as e};\n        let _ = e::var(\"A\");"),
            body("use std::env::{self};"),
            body("use super::var as v;"),
            body("use std::path::*;"),
            body("use std::path::{var, *};"),
            body("use std::env::{var, path};"),
        ];
        let mut wrong = Vec::new();
        for text in &refused {
            let got = writes("tests/a.rs", text, true);
            if got.is_empty() {
                wrong.push(format!("not refused: {text:?}"));
            }
        }
        for text in &passed {
            let got = writes("tests/a.rs", text, true);
            if !got.is_empty() {
                wrong.push(format!("refused at {got:?}: {text:?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_call_of_a_function_s_result_in_macro_tokens_is_no_bare_call() {
        let cases: &[(&str, &[usize])] = &[
            // The controls: the name is an argument of a call, whose result is called.
            (
                "fn t() {\n    assert!(pick(set_var)(\"A\", \"1\") == ());\n}\n",
                &[],
            ),
            ("fn t() {\n    assert_eq!(pick(set_hook)(f), ());\n}\n", &[]),
            // The same in code is no bare call either.
            ("fn t() {\n    pick(set_var)(\"A\", \"1\");\n}\n", &[]),
            // The parentheses that are groups still count.
            (
                "fn t() {\n    assert!(unsafe { ((set_var))(\"A\", \"1\") } == ());\n}\n",
                &[2],
            ),
            ("fn t() {\n    assert_eq!(((set_hook))(f), ());\n}\n", &[2]),
            (
                "fn t() {\n    assert!((set_var)(\"A\", \"1\") == ());\n}\n",
                &[2],
            ),
        ];
        let wrong = wrong("tests/a.rs", true, cases);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_renamed_import_of_a_write_s_name_says_to_rename_the_function() {
        let d = scratch("renamed_import");
        put(
            &d,
            "crates/a/src/helper_tests.rs",
            b"use helpers::set_var as put;\nfn t() {\n    put(\"A\", \"1\");\n}\n",
        );
        put(
            &d,
            "crates/a/src/path_tests.rs",
            b"fn t() {\n    std::env::set_var(\"A\", \"1\");\n}\n",
        );
        let found = check(&mockspace::Reading::new(&d).view(), &d.join("crates"));
        let _ = std::fs::remove_dir_all(&d);
        let message = |path: &str| {
            found
                .iter()
                .find(|e| e.path.as_deref() == Some(path))
                .map(|e| e.message.clone())
                .unwrap_or_default()
        };
        let renamed = message("crates/a/src/helper_tests.rs");
        assert!(renamed.contains("own_process"), "{found:?}");
        assert!(renamed.contains("rename"), "{found:?}");
        // The control: a write by its path is no function of the file's own.
        let path = message("crates/a/src/path_tests.rs");
        assert!(
            path.contains("own_process") && !path.contains("rename"),
            "{found:?}"
        );
    }
}
