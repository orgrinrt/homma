//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A content repository for `homma start`: the fixture of the surface of a seat, committed, with
//! the `[start]` table a test gives and the rows a test adds, and `homma start` run over it.

use std::path::{Path, PathBuf};

use super::bin;
use super::seats::{put, run_git, text};
use super::surface::{PRESENT, config};

/// The table the tests read a payload with: the field `source`, three words, one of them binding.
pub const TABLE: &str = "[start]\nsource_field = \"source\"\nsources = [\"startup\", \"resume\", \"clear\"]\nbinds = \
     [\"startup\"]\n";

/// The fixture committed with `table` after its manifest and `rows` appended to its classes, the
/// role `builder` set by the key. The manifest holds `[session] role = "builder"` already.
pub fn content(table: &str, rows: &str) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    content_in(d.path(), table, rows);
    d
}

/// The same fixture written and committed in the directory `dir`, which is there and empty.
pub fn content_in(dir: &Path, table: &str, rows: &str) {
    for (rel, body) in PRESENT {
        let body = match *rel {
            "homma.toml" => format!("{body}\n{table}"),
            "registry/classes.toml" => format!("{body}\n{rows}"),
            _ => (*body).to_string(),
        };
        put(dir, rel, &body);
    }
    put(dir, ".gitignore", super::seats::IGNORED);
    run_git(dir, &["init", "-q"]);
    run_git(dir, &["add", "."]);
    run_git(dir, &["commit", "-q", "-m", "rows"]);
}

/// A program file of the content repository that prints `body` as a script, made executable and
/// committed.
pub fn program(root: &Path, rel: &str, body: &str) {
    put(root, rel, &format!("#!/bin/sh\n{body}\n"));
    let path = root.join(rel);
    let mut mode = std::fs::metadata(&path).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o755);
    std::fs::set_permissions(&path, mode).unwrap();
    run_git(root, &["add", rel]);
    run_git(root, &["commit", "-q", "-m", rel]);
}

/// The variables the fixture's reported miss and stopping miss lie on: the token is set by every
/// run unless a test removes it, and the region is left to be a reported miss.
const TOKEN: (&str, &str) = ("FIXTURE_TOKEN", "set");

/// `homma start <args>` over `root` with `payload` on its input, the host's config directory under
/// `root`, and `vars` in the environment of the run.
pub fn run(
    root: &Path,
    args: &[&str],
    payload: &str,
    vars: &[(&str, &str)],
) -> std::process::Output {
    run_in(root, root, None, args, payload, vars)
}

/// The same run from the working directory `cwd`, with `CLAUDE_PROJECT_DIR` naming `project` where
/// it is given and unset where it is not, for the child process alone.
pub fn run_in(
    root: &Path,
    cwd: &Path,
    project: Option<&Path>,
    args: &[&str],
    payload: &str,
    vars: &[(&str, &str)],
) -> std::process::Output {
    std::fs::create_dir_all(config(root)).unwrap();
    let mut cmd = bin();
    cmd.arg("--config")
        .arg(root.join("homma.toml"))
        .arg("start")
        .args(args)
        .current_dir(cwd)
        .write_stdin(payload.to_string());
    match project {
        Some(dir) => cmd.env("CLAUDE_PROJECT_DIR", dir),
        None => cmd.env_remove("CLAUDE_PROJECT_DIR"),
    };
    for (name, value) in environment(root, vars) {
        match value {
            Some(value) => cmd.env(name, value),
            None => cmd.env_remove(name),
        };
    }
    cmd.output().unwrap()
}

/// `homma start` with `args` over `root` begun and not waited on, its input open for the test to
/// write and close, its output let go: the test's own child, which it ends.
pub fn spawned(root: &Path, args: &[&str]) -> std::process::Child {
    std::fs::create_dir_all(config(root)).unwrap();
    let mut cmd = std::process::Command::new(bin().get_program());
    cmd.arg("--config")
        .arg(root.join("homma.toml"))
        .arg("start")
        .args(args)
        .current_dir(root)
        .env_remove("CLAUDE_PROJECT_DIR")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    for (name, value) in environment(root, &[]) {
        match value {
            Some(value) => cmd.env(name, value),
            None => cmd.env_remove(name),
        };
    }
    cmd.spawn().unwrap()
}

/// What a run of `homma start` over `root` sets in its environment, in the order it is set: each
/// name with its value, or none where the run is to go without it.
pub fn environment(root: &Path, vars: &[(&str, &str)]) -> Vec<(String, Option<String>)> {
    let mut set = vec![
        (
            "CLAUDE_CONFIG_DIR".to_string(),
            Some(config(root).to_string_lossy().into_owned()),
        ),
        ("FIXTURE_REGION".to_string(), None),
        ("FIXTURE_TOKEN".to_string(), None),
        (TOKEN.0.to_string(), Some(TOKEN.1.to_string())),
    ];
    for (name, value) in vars {
        set.push((
            (*name).to_string(),
            (*value != UNSET).then(|| (*value).to_string()),
        ));
    }
    set
}

/// The value that takes a variable out of a run's environment.
pub const UNSET: &str = "\0unset";

/// The table the prompt tests read with: the payload's source and prompt fields, and the field a
/// prompt names its role at.
pub const PROMPT_TABLE: &str = "[start]\nsource_field = \"source\"\nprompt_field = \"prompt\"\nrole_field = \
     \"role\"\nsources = [\"startup\", \"resume\", \"clear\"]\nbinds = [\"startup\"]\n";

/// The fixture's seat given a class that asks the prompt for `fields`, committed.
pub fn asks(root: &Path, fields: &[&str]) {
    let list: Vec<String> = fields.iter().map(|f| format!("{f:?}")).collect();
    super::surface::edit(
        root,
        "registry/classes.toml",
        "classes = [\"building\", \"reading\"",
        "classes = [\"asking\", \"building\", \"reading\"",
    );
    let file = root.join("registry/classes.toml");
    let mut rows = std::fs::read_to_string(&file).unwrap();
    rows.push_str(&format!(
        "\n[[seat_class]]\nid = \"asking\"\ndescription = \"Asks.\"\nprompt_fields = [{}]\n",
        list.join(", ")
    ));
    std::fs::write(file, rows).unwrap();
    run_git(root, &["commit", "-qam", "a class that asks"]);
}

/// `homma start prompt --text` over `root` with `text` on its input.
pub fn prompt(root: &Path, text: &str) -> std::process::Output {
    run(root, &["prompt", "--text"], text, &[])
}

/// `homma start prompt` with the payload a host would hand for the prompt `text`.
pub fn prompted(root: &Path, text: &str) -> std::process::Output {
    let payload = serde_json::json!({ "prompt": text }).to_string();
    run(root, &["prompt"], &payload, &[])
}

/// `homma start prompt --text` with `vars` in the environment of the run.
pub fn prompt_with(root: &Path, text: &str, vars: &[(&str, &str)]) -> std::process::Output {
    run(root, &["prompt", "--text"], text, vars)
}

/// `homma start field <name>`.
pub fn field(root: &Path, name: &str) -> std::process::Output {
    run(root, &["field", name], "", &[])
}

/// The clone's own file, made as `homma local init` makes it, with no role in it.
pub fn own_file(root: &Path) {
    put(
        root,
        "homma.local.toml",
        "[instance]\nwork = \"w\"\nrepos = []\n",
    );
}

/// The role the clone's own file holds, where it holds one.
pub fn local_role(root: &Path) -> Option<String> {
    let text = std::fs::read_to_string(root.join("homma.local.toml")).ok()?;
    let value: toml::Value = toml::from_str(&text).unwrap();
    Some(value.get("session")?.get("role")?.as_str()?.to_string())
}

/// The role the binding record holds, where a seat is bound.
pub fn bound_role(root: &Path) -> Option<String> {
    let text = super::seats::record(root)?;
    let value: toml::Value = toml::from_str(&text).unwrap();
    Some(value.get("role")?.as_str()?.to_string())
}

/// Whether the flag `key` of the record is set.
pub fn flag(root: &Path, key: &str) -> bool {
    record(root)
        .and_then(|r| r.get(key).and_then(toml::Value::as_bool))
        .unwrap_or(false)
}

/// The value the record holds for the prompt's field `name`.
pub fn held_field(root: &Path, name: &str) -> Option<String> {
    let r = record(root)?;
    Some(r.get("fields")?.get(name)?.as_str()?.to_string())
}

/// The record with `change` made to it, written back whole.
pub fn edit_record(root: &Path, change: impl FnOnce(&mut toml::value::Table)) {
    let mut value = record(root).expect("a record stands");
    change(value.as_table_mut().unwrap());
    std::fs::write(record_path(root), toml::to_string(&value).unwrap()).unwrap();
}

/// The manifest committed without its `[session] role`, so no role is found.
pub fn without_a_role(root: &Path) {
    super::surface::edit(root, "homma.toml", "role = \"builder\"\n", "");
    run_git(root, &["commit", "-qam", "no role"]);
}

/// A start of `source` by the payload a host would hand.
pub fn at(root: &Path, source: &str) -> std::process::Output {
    run(root, &[], &format!("{{\"source\":\"{source}\"}}"), &[])
}

/// A start by hand: its input holds nothing.
pub fn by_hand(root: &Path) -> std::process::Output {
    run(root, &[], "", &[])
}

/// Where the start record of the clone at `root` lies.
pub fn record_path(root: &Path) -> PathBuf {
    root.join(".git/homma/start.toml")
}

/// The start record, parsed, where there is one.
pub fn record(root: &Path) -> Option<toml::Value> {
    let text = std::fs::read_to_string(record_path(root)).ok()?;
    Some(toml::from_str(&text).unwrap())
}

/// The sources the record holds, in order.
pub fn sources(root: &Path) -> Vec<String> {
    record(root)
        .and_then(|r| r.get("sources").cloned())
        .map(|s| {
            s.as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// The text of a field of the record that is a word, where it is set.
pub fn word(root: &Path, key: &str) -> Option<String> {
    record(root)?.get(key)?.as_str().map(str::to_string)
}

/// Whether the binding record of the clone stands.
pub fn bound(root: &Path) -> bool {
    super::seats::record(root).is_some()
}

/// Exit and printed text of a run, for an assertion's message.
pub fn said(out: &std::process::Output) -> String {
    format!("exit {:?}: {}", out.status.code(), text(out))
}

/// The fixture at `root` given two classes with an agent facet and the templates they name, the
/// template of a third persona that no class names, and a class that dispatches the two, which its
/// seat holds, so the seat a start binds is given both agent files; committed.
pub fn with_agent_classes(root: &Path) {
    super::surface::edit(
        root,
        "registry/classes.toml",
        "\"building\", \"reading\"",
        "\"building\", \"reading\", \"dispatching\"",
    );
    for (rel, body) in super::seats::TEMPLATES {
        put(root, rel, body);
    }
    put(
        root,
        ".shared/agents/spare.md.tmpl",
        "---\nname: spare\ndescription: A persona no class names.\n---\n\nBody of {{ name }}.\n",
    );
    let classes = root.join("registry/classes.toml");
    let mut rows = std::fs::read_to_string(&classes).unwrap();
    rows.push_str(
        "\n[[seat_class]]\nid = \"voicing\"\ndescription = \"d\"\nagent = \"coordinating\"\n\n\
         [[seat_class]]\nid = \"checking\"\ndescription = \"d\"\nagent = \"reviewing\"\n\n\
         [[seat_class]]\nid = \"dispatching\"\ndescription = \"d\"\ndispatches = [\"voicing\", \"checking\"]\n",
    );
    std::fs::write(&classes, rows).unwrap();
    run_git(root, &["add", ".shared", "registry"]);
    run_git(root, &["commit", "-qm", "two classes with an agent facet"]);
}

/// Every entry under `dir`, git's own among them, as its path below `dir` with the bytes of a file,
/// sorted, none for a directory that is not there: a listing a test takes before and after a run to show that it wrote nothing.
pub fn listing(dir: &Path) -> Vec<(String, Option<Vec<u8>>)> {
    fn walk(base: &Path, at: &Path, out: &mut Vec<(String, Option<Vec<u8>>)>) {
        let Ok(entries) = std::fs::read_dir(at) else {
            return;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            let rel = path.strip_prefix(base).unwrap().display().to_string();
            if path.is_dir() && !path.is_symlink() {
                out.push((rel, None));
                walk(base, &path, out);
            } else {
                out.push((rel, Some(std::fs::read(&path).unwrap_or_default())));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}
