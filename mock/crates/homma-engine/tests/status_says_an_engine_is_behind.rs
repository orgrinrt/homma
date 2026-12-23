//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma status` on an engine whose pin has moved on, through the binary, with a script on the
//! path standing in for the launcher. The script records each call of it, so what is asserted of
//! a case that says nothing is that the launcher was not asked, and not only that no line came.

#![cfg(unix)]

mod support;

use std::path::PathBuf;

use assert_cmd::Command;
use support::{bin, minimal_config_toml};

/// The commit the lock holds and the engine was told.
const HELD: &str = "1111111111111111111111111111111111111111";
/// A newer head of the branch.
const HEAD: &str = "2222222222222222222222222222222222222222";
const URL: &str = "https://example.invalid/homma.git";

/// A workspace pinned by `pin`, with a lock and a launcher that answers for it.
struct Pinned {
    dir: tempfile::TempDir,
}

impl Pinned {
    fn new(pin: &str, lock: &str, answer: &str) -> Pinned {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("homma.toml"),
            format!(
                "{pin}\nhomma_git = \"{URL}\"\ncontent_repo = \"c\"\n{}\n[status]\npin_limit_millis = 60000\n",
                minimal_config_toml()
            ),
        )
        .unwrap();
        std::fs::write(dir.path().join("homma.lock"), lock).unwrap();
        std::fs::create_dir(dir.path().join("path")).unwrap();
        let made = Pinned {
            dir,
        };
        made.launcher(answer, 0);
        made
    }

    /// The branch `dev` locked to [`HELD`], and a launcher whose last ask found [`HEAD`].
    fn behind() -> Pinned {
        Pinned::new(
            "homma_branch = \"dev\"",
            &lock("branch", "dev", URL, HELD, ""),
            &answer("branch", "dev", "", "", "", HEAD),
        )
    }

    /// Put a launcher on the path that records its call, prints `answer` and ends with `code`.
    fn launcher(&self, answer: &str, code: i32) {
        std::fs::write(self.dir.path().join("answer"), answer).unwrap();
        let here = self.dir.path().display();
        homma_fixture::script(
            &self.dir.path().join("path/homma"),
            &format!(
                "#!/bin/sh\necho \"$HOMMA_ROOT $*\" >> '{here}/calls'\necho \"$RUSTUP_AUTO_INSTALL\" > '{here}/fetches'\ncat '{here}/answer'\nexit \
                 {code}\n"
            ),
            0o755,
        );
    }

    /// Tell `call` what the launcher tells an engine at `commit`, or nothing, with this launcher
    /// first on the path.
    fn tell(&self, call: &mut Command, commit: Option<&str>) {
        let mut path = vec![self.dir.path().join("path")];
        path.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
        call.env("PATH", std::env::join_paths(path).unwrap())
            .env_remove("HOMMA_ENGINE_COMMIT")
            .env_remove("HOMMA_ENGINE_URL");
        if let Some(commit) = commit {
            call.env("HOMMA_ENGINE_COMMIT", commit)
                .env("HOMMA_ENGINE_URL", URL);
        }
    }

    /// The call of the status in the format `output`, the engine told `commit` where one is given.
    fn call(&self, output: &str, commit: Option<&str>, more: &[&str]) -> Command {
        let mut call = bin();
        call.arg("--dir").arg(self.dir.path());
        call.args(["--output", output, "status"]).args(more);
        self.tell(&mut call, commit);
        call
    }

    fn status(&self, output: &str, commit: Option<&str>, more: &[&str]) -> String {
        let out = self.call(output, commit, more).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    /// Have the manifest name `url`, or none, in the place of [`URL`].
    fn names_url(&self, url: Option<&str>) {
        let path = self.dir.path().join("homma.toml");
        let text = std::fs::read_to_string(&path).unwrap();
        let kept = text.lines().filter(|line| !line.starts_with("homma_git"));
        let mut lines: Vec<String> = kept.map(str::to_owned).collect();
        lines.splice(0 .. 0, url.map(|url| format!("homma_git = \"{url}\"")));
        std::fs::write(&path, lines.join("\n")).unwrap();
    }

    fn document(&self) -> serde_json::Value {
        serde_json::from_str(&self.status("json", Some(HELD), &[])).unwrap()
    }

    fn calls(&self) -> String {
        std::fs::read_to_string(self.dir.path().join("calls")).unwrap_or_default()
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.dir.path().join(name), text).unwrap();
    }

    /// Neither the line nor the key, and the launcher asked as often as `asked` says.
    #[track_caller]
    fn says_nothing(&self, commit: Option<&str>, more: &[&str], asked: usize) {
        let text = self.status("human", commit, more);
        assert!(!text.contains("behind"), "{text}");
        let doc: serde_json::Value =
            serde_json::from_str(&self.status("json", commit, more)).unwrap();
        assert!(doc["workspace"].get("behind").is_none(), "{doc}");
        assert_eq!(self.calls().lines().count(), 2 * asked, "{}", self.calls());
    }
}

/// A lock as the launcher writes one, `rest` its further lines.
fn lock(form: &str, value: &str, url: &str, commit: &str, rest: &str) -> String {
    format!(
        "# written by homma; `homma pin update` moves it\nform = \"{form}\"\nvalue = \
         \"{value}\"\nurl = \"{url}\"\ncommit = \"{commit}\"\n{rest}"
    )
}

/// The lines of `homma pin`, for a lock at [`HELD`].
fn answer(
    form: &str,
    value: &str,
    version: &str,
    inside: &str,
    outside: &str,
    head: &str,
) -> String {
    format!(
        "form={form}\nvalue={value}\nurl={URL}\ncommit={HELD}\ntag={version}\nversion={version}\n\
         from=lock\ntarget=x\nbuilt=no-table\nengine=/e\nfollows=yes\nasked=1700000000\n\
         answered=yes\nnewer_inside={inside}\nnewer_outside={outside}\nnewer_head={head}\n"
    )
}

// Mutation that fails it: the line left out, the lock's commit and the head changed about, or the
// launcher asked of another directory than the workspace.
#[test]
fn a_branch_with_a_newer_head_is_said_in_one_line_and_carried_in_the_document() {
    let w = Pinned::behind();
    let text = w.status("human", Some(HELD), &[]);
    let said: Vec<&str> = text.lines().filter(|l| l.contains("behind")).collect();
    assert_eq!(said, [
        "  this engine is behind its pin: the branch dev is at 222222222222, homma.lock holds \
         111111111111; `homma pin update` moves it"
    ]);
    assert_eq!(
        w.document()["workspace"]["behind"],
        serde_json::json!({
            "form": "branch",
            "value": "dev",
            "newest": HEAD,
            "holds": HELD,
            "asked": 1_700_000_000_u64,
        })
    );
    let root = w.dir.path().canonicalize().unwrap();
    for call in w.calls().lines() {
        let (at, verb) = call.split_once(' ').unwrap();
        assert_eq!(
            (PathBuf::from(at).canonicalize().unwrap(), verb),
            (root.clone(), "pin")
        );
    }
}

// Mutation that fails it: a branch's head read alone, or the locked commit said where the pin
// names versions.
#[test]
fn a_range_with_a_newer_version_inside_it_is_said_by_the_versions() {
    let held = "tag = \"0.4.1\"\nversion = \"0.4.1\"\n";
    let w = Pinned::new(
        "homma_version = \"^0.4\"",
        &lock("range", "^0.4", URL, HELD, held),
        &answer("range", "^0.4", "0.4.1", "0.4.2", "0.5.0", ""),
    );
    let text = w.status("human", Some(HELD), &[]);
    assert!(
        text.contains("the range ^0.4 is at 0.4.2, homma.lock holds 0.4.1; `homma pin update`"),
        "{text}"
    );
    assert_eq!(w.document()["workspace"]["behind"]["newest"], "0.4.2");
}

// Mutation that fails it: an engine with nothing newer said to be behind; a version outside the
// range taken for one of the pin's; what a launcher that failed printed taken for an answer; the
// answer of another commit than the lock's.
#[test]
fn nothing_newer_of_the_pin_and_no_answer_say_nothing() {
    let w = Pinned::behind();
    w.launcher(&answer("branch", "dev", "", "", "", ""), 0);
    w.says_nothing(Some(HELD), &[], 1);

    let w = Pinned::behind();
    w.launcher(&answer("range", "^0.4", "0.4.1", "", "0.5.0", ""), 0);
    w.says_nothing(Some(HELD), &[], 1);

    let w = Pinned::behind();
    w.launcher(&answer("branch", "dev", "", "", "", HEAD), 1);
    w.says_nothing(Some(HELD), &[], 1);

    let w = Pinned::behind();
    let other = answer("branch", "dev", "", "", "", HEAD).replace(HELD, &"3".repeat(40));
    w.launcher(&other, 0);
    w.says_nothing(Some(HELD), &[], 1);
}

// Mutation that fails it: the launcher asked where its answer would come from a remote, or for an
// engine that is not the one of the lock, or for a call that names what it reads.
#[test]
fn the_launcher_is_not_asked_where_the_lock_is_not_the_one_this_engine_runs_from() {
    let w = Pinned::behind();
    w.says_nothing(None, &[], 0);
    w.says_nothing(Some(HEAD), &[], 0);
    w.says_nothing(Some(HELD), &["--only", "forges"], 0);
    for text in [
        lock("branch", "main", URL, HELD, ""),
        lock("tag", "dev", URL, HELD, "tag = \"dev\"\n"),
        lock(
            "branch",
            "dev",
            "https://example.invalid/other.git",
            HELD,
            "",
        ),
        "form = \"branch\"\n".to_owned(),
    ] {
        w.write("homma.lock", &text);
        w.says_nothing(Some(HELD), &[], 0);
    }
    std::fs::remove_file(w.dir.path().join("homma.lock")).unwrap();
    w.says_nothing(Some(HELD), &[], 0);

    // The lock is of the pin that runs, which a layer git does not track holds.
    let w = Pinned::behind();
    w.write("homma.local.toml", "homma_branch = \"dev\"\n");
    w.says_nothing(Some(HELD), &[], 0);
    // The control: the same workspace without the layer asks.
    std::fs::remove_file(w.dir.path().join("homma.local.toml")).unwrap();
    assert!(w.status("human", Some(HELD), &[]).contains("behind"));
}

// Mutation that fails it: the lock held against what the engine was told alone, with which the
// launcher asks the remote the manifest names.
#[test]
fn the_launcher_is_not_asked_over_a_manifest_that_names_another_url_than_the_lock() {
    let w = Pinned::behind();
    w.names_url(Some("https://changed.invalid/homma.git"));
    w.says_nothing(Some(HELD), &[], 0);
    w.names_url(None);
    w.says_nothing(Some(HELD), &[], 0);
}

// Mutation that fails it: a manifest that names no url taken for one no lock is of, or the default
// the engine holds another than the launcher's, whose own it is.
#[test]
fn a_manifest_that_names_no_url_is_of_the_launchers_default() {
    let default = homma::TOOL.default_url;
    assert_eq!(homma_core::engine_behind::DEFAULT_URL, default);
    let w = Pinned::behind();
    w.names_url(None);
    w.write("homma.lock", &lock("branch", "dev", default, HELD, ""));
    let mut call = w.call("human", Some(HELD), &[]);
    let out = call.env("HOMMA_ENGINE_URL", default).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("behind"), "{text}");
}

// Mutation that fails it: the check made of the file that was named, where the launcher reads
// `homma.toml` beside it.
#[test]
fn the_launcher_is_not_asked_for_a_manifest_of_another_name() {
    let w = Pinned::behind();
    let named = w.dir.path().join("alt.toml");
    std::fs::copy(w.dir.path().join("homma.toml"), &named).unwrap();
    let mut call = bin();
    call.arg("--config").arg(&named).arg("status");
    w.tell(&mut call, Some(HELD));
    let out = call.output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(!text.contains("behind"), "{text}");
    assert_eq!(w.calls(), "");
}

// Mutation that fails it: the launcher started with the variable as it was, with which a toolchain
// that the workspace names and the machine lacks is fetched.
#[test]
fn the_launcher_is_told_to_fetch_no_toolchain() {
    let w = Pinned::behind();
    w.status("human", Some(HELD), &[]);
    let told = std::fs::read_to_string(w.dir.path().join("fetches")).unwrap();
    assert_eq!(told, "0\n");
}

// Mutation that fails it: a launcher that is not there taken for a failure of the status.
#[test]
fn a_status_with_no_launcher_on_the_path_goes_on() {
    let w = Pinned::behind();
    std::fs::remove_file(w.dir.path().join("path/homma")).unwrap();
    let mut call = bin();
    call.arg("--dir").arg(w.dir.path()).arg("status");
    call.env("PATH", w.dir.path().join("path"))
        .env("HOMMA_ENGINE_COMMIT", HELD)
        .env("HOMMA_ENGINE_URL", URL);
    let out = call.output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(!String::from_utf8(out.stdout).unwrap().contains("behind"));
}

/// Have the launcher of `w` take `seconds` to answer, and the manifest wait `millis` for it.
fn answers_after(w: &Pinned, seconds: &str, millis: &str) {
    let manifest = w.dir.path().join("homma.toml");
    let text = std::fs::read_to_string(&manifest).unwrap();
    let bound = text.replace("pin_limit_millis = 60000", millis);
    assert_ne!(bound, text, "the manifest has no bound to change");
    std::fs::write(&manifest, bound).unwrap();
    let here = w.dir.path().display();
    homma_fixture::script(
        &w.dir.path().join("path/homma"),
        &format!(
            "#!/bin/sh\necho \"$*\" >> '{here}/calls'\nsleep {seconds}\ncat '{here}/answer'\n"
        ),
        0o755,
    );
}

// Mutation that fails it: the launcher waited for with no bound, with which the line comes once it
// answers.
#[test]
fn a_launcher_that_does_not_answer_within_the_bound_is_not_waited_for() {
    let w = Pinned::behind();
    answers_after(&w, "8", "pin_limit_millis = 100");
    let text = w.status("human", Some(HELD), &[]);
    assert!(!text.contains("behind"), "{text}");
    assert!(text.contains("workspace"), "{text}");
    assert_eq!(w.calls(), "pin\n");
}

// Mutation that fails it: another default, with which a launcher that never answers holds a status
// for as long as that is.
#[test]
fn with_no_bound_set_a_launcher_that_does_not_answer_is_given_up() {
    let w = Pinned::behind();
    answers_after(&w, "15", "");
    assert!(!w.status("human", Some(HELD), &[]).contains("behind"));
    assert_eq!(w.calls(), "pin\n");
}

// Mutation that fails it: the bound of the manifest passed over for the default, which is shorter
// than this launcher takes.
#[test]
fn a_launcher_that_answers_late_within_a_longer_bound_is_heard() {
    let w = Pinned::behind();
    answers_after(&w, "3", "pin_limit_millis = 60001");
    assert!(w.status("human", Some(HELD), &[]).contains("behind"));
}
