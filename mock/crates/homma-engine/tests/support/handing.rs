//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Handing a failure on, in a fixture: the program `[start] file` names, the files the hander
//! keeps in the tree's git directory, and the starts that make failures to hand.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Child;

use super::start::{content, program, run, said};
use super::steps::{step, wait, with_steps};

/// The program that takes every failure it is handed: a line a call, the id and then the line.
pub const TAKES: &str = "printf '%s|%s\\n' \"$1\" \"$2\" >> filed.log";

/// The program that takes a failure only where the file `take` lies under the root, and otherwise
/// exits 1 after writing the id it was refused on a line of `refused.log`.
pub const TAKES_ON_GO: &str = "if test -e take; then printf '%s|%s\\n' \"$1\" \"$2\" >> filed.log; \
                               else echo \"$1\" >> refused.log; exit 1; fi";

/// A step that passes where the file `ok` lies under the root and otherwise exits 1.
pub fn flaky(id: &str, fields: &str) -> (String, String) {
    step(id, &["sh", "-c", "test -e ok"], fields)
}

/// The fixture whose seat runs `steps`, with `file` naming the program `scripts/file-it` that runs
/// `body`, and `extra` written after it in `[start]`.
pub fn with_file(steps: &[(String, String)], extra: &str, body: &str) -> tempfile::TempDir {
    let table = format!(
        "{}file = [\"scripts/file-it\"]\n{extra}",
        super::start::TABLE
    );
    let d = with_steps(&table, steps, &[]);
    program(d.path(), "scripts/file-it", body);
    d
}

/// The fixture with a step none of whose failures a program is named for: `[start] file` unset.
pub fn without_file(steps: &[(String, String)]) -> tempfile::TempDir {
    with_steps(super::start::TABLE, steps, &[])
}

/// A start of `source` with the variable the fixture's miss lies on set, so no miss is reported.
pub fn start(root: &Path, source: &str) -> std::process::Output {
    let out = run(root, &[], &format!("{{\"source\":\"{source}\"}}"), &[(
        "FIXTURE_REGION",
        "north",
    )]);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    out
}

/// A start of `source` and the wait for its steps, whose output is what `wait` printed.
pub fn started(root: &Path, source: &str) -> std::process::Output {
    start(root, source);
    wait(root)
}

/// What the program `scripts/file-it` took, one `id|line` a call.
pub fn took(root: &Path) -> Vec<String> {
    lines(&root.join("filed.log"))
}

/// The ids the program took, in order.
pub fn took_ids(root: &Path) -> Vec<String> {
    took(root)
        .iter()
        .map(|l| l.split('|').next().unwrap().to_string())
        .collect()
}

/// The lines of the file at `path`, none where it is not there.
pub fn lines(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .map(|t| t.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

/// The file of ids handed, as the tree keeps it.
pub fn filed(root: &Path) -> Vec<String> {
    lines(&root.join(".git/homma/start-filed"))
}

/// Where the file of failures owed lies.
pub fn owed_path(root: &Path) -> PathBuf {
    root.join(".git/homma/start-owed.toml")
}

/// Where the file of the hand-on lock lies.
pub fn lock_path(root: &Path) -> PathBuf {
    root.join(".git/homma/start-hand-on.lock")
}

/// The entries of the file of failures owed, as a test reads them: the id, the line and whether it
/// is the pass of a kind, in the order the file holds them.
pub fn owed(root: &Path) -> Vec<(String, String, bool)> {
    let Ok(text) = std::fs::read_to_string(owed_path(root)) else {
        return Vec::new();
    };
    let table: toml::Table = toml::from_str(&text).unwrap();
    table
        .get("owed")
        .and_then(|v| v.as_array())
        .map(|entries| {
            entries
                .iter()
                .map(|e| {
                    let field = |k: &str| {
                        e.get(k)
                            .and_then(|v| v.as_str())
                            .unwrap_or_default()
                            .to_string()
                    };
                    (
                        field("id"),
                        field("line"),
                        e.get("passed").and_then(|v| v.as_bool()).unwrap_or(false),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The ids of the failures owed, passes left out.
pub fn owed_ids(root: &Path) -> Vec<String> {
    owed(root)
        .into_iter()
        .filter(|(_, _, passed)| !passed)
        .map(|(id, ..)| id)
        .collect()
}

/// The file of failures owed written as `entries`, a failure each as an id and a line.
pub fn seed_owed(root: &Path, entries: &[(&str, &str)]) {
    std::fs::create_dir_all(root.join(".git/homma")).unwrap();
    let text: String = entries
        .iter()
        .map(|(id, line)| {
            format!("[[owed]]\nid = \"{id}\"\nline = \"{line}\"\nseen = \"2026-12-13T10:00:00Z\"\n")
        })
        .collect();
    std::fs::write(owed_path(root), text).unwrap();
}

/// The file of ids handed written as `ids`.
pub fn seed_filed(root: &Path, ids: &[&str]) {
    std::fs::create_dir_all(root.join(".git/homma")).unwrap();
    std::fs::write(root.join(".git/homma/start-filed"), ids.join("\n") + "\n").unwrap();
}

/// The hand-on lock of the tree held by the test, until this is dropped.
pub struct Held(File);

impl Held {
    /// The lock taken, blocking where something holds it.
    pub fn of(root: &Path) -> Self {
        std::fs::create_dir_all(root.join(".git/homma")).unwrap();
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(lock_path(root))
            .unwrap();
        file.lock().unwrap();
        Self(file)
    }
}

/// A process of the test's own, ended and waited on when the test ends, and the file `go` under
/// the root created first so a program waiting for it ends too.
pub struct Own(pub Child, pub PathBuf);

impl Drop for Own {
    fn drop(&mut self) {
        let _ = std::fs::write(&self.1, "");
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A fixture content repository whose seat runs no step, for a start that only hands on.
pub fn bare(extra: &str, body: &str) -> tempfile::TempDir {
    let table = format!(
        "{}file = [\"scripts/file-it\"]\n{extra}",
        super::start::TABLE
    );
    let d = content(&table, "");
    program(d.path(), "scripts/file-it", body);
    d
}
