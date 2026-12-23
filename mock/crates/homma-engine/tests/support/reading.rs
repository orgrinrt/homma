//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A workspace `homma read` is run in, and the stand-in for the model it asks: a script that notes
//! each call, by what it was asked for, and answers with what the test wrote.

use std::fs;
use std::path::{Path, PathBuf};

use super::{bin, git_in, minimal_config_toml};

/// The size up to which the planted workspace prints a file whole.
pub const WHOLE: usize = 5000;

/// An abstract that says it holds `holds`.
pub fn an_abstract(holds: &str) -> String {
    format!("A list of lines.\n- line 2: the second line\nHolds: {holds}")
}

pub const SUMMARY: &str = "- line 1: the first line\n- line 2: the second line";

/// What a run printed and how it ended.
#[derive(Debug)]
pub struct Said {
    pub out:  String,
    pub err:  String,
    pub code: Option<i32>,
}

pub struct Space {
    dir:      tempfile::TempDir,
    pub root: PathBuf,
}

/// A repository at `root` with an identity of its own.
pub fn repository(root: &Path) {
    fs::create_dir_all(root).unwrap();
    git_in(root, &["init", "-q", "-b", "main"]);
    for (key, value) in [("user.email", "t@t"), ("user.name", "t"), ("commit.gpgsign", "false")] {
        git_in(root, &["config", key, value]);
    }
}

impl Space {
    /// A workspace whose repository holds its manifest, with the pass on.
    pub fn new() -> Self {
        Self::with("")
    }

    /// [`Space::new`] with `more` at the end of the manifest.
    pub fn with(more: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap().join("space");
        repository(&root);
        let space = Self {
            dir,
            root,
        };
        let model = space.aside("model");
        homma_fixture::script(
            &model,
            &format!(
                "#!/bin/sh\nfor last; do :; done\ncat > {input}\nif grep -q '^Holds: whole' \"$last\"; \
                 then kind=abstract; else kind=summary; fi\necho $kind >> {calls}\ncat {dir}/$kind.json\n",
                input = space.aside("input").display(),
                calls = space.aside("calls").display(),
                dir = space.dir.path().display(),
            ),
            0o755,
        );
        space.answers("abstract", &an_abstract("part"));
        space.answers("summary", SUMMARY);
        fs::write(
            space.root.join("homma.toml"),
            format!(
                "content_repo = \"local\"\n{}\n[summary]\nenabled = true\ncommand = \"{}\"\n\n[more]\n\
                 cap_bytes = 100\n{}{more}",
                minimal_config_toml(),
                model.display(),
                if more.contains("[read]") {
                    String::new()
                } else {
                    format!("\n[read]\nwhole_bytes = {WHOLE}\n")
                },
            ),
        )
        .unwrap();
        fs::write(space.root.join(".gitignore"), "/private/\n").unwrap();
        space.commit("the manifest");
        space
    }

    /// A path beside the workspace, which no repository holds.
    pub fn aside(&self, name: &str) -> PathBuf {
        self.dir.path().canonicalize().unwrap().join(name)
    }

    /// What the model answers when it is asked for `kind`, `abstract` or `summary`.
    pub fn answers(&self, kind: &str, text: &str) {
        fs::write(
            self.aside(&format!("{kind}.json")),
            serde_json::json!({ "is_error": false, "result": text }).to_string(),
        )
        .unwrap();
    }

    /// The calls made so far, each by what it was asked for.
    pub fn calls(&self) -> Vec<String> {
        fs::read_to_string(self.aside("calls"))
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect()
    }

    pub fn write(&self, name: &str, text: &str) {
        let path = self.root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub fn commit(&self, why: &str) {
        git_in(&self.root, &["add", "."]);
        git_in(&self.root, &["commit", "-qm", why]);
    }

    /// `text` at `name`, committed.
    pub fn holds(&self, name: &str, text: &str) {
        self.write(name, text);
        self.commit(name);
    }

    /// `homma read <args>` from the root of the workspace.
    pub fn read(&self, args: &[&str]) -> Said {
        self.run(&self.root, &[&["read"], args].concat())
    }

    /// `homma <args>` in the workspace at `root`.
    pub fn run(&self, root: &Path, args: &[&str]) -> Said {
        self.ended(bin().current_dir(root).args(args))
    }

    /// `homma <args>` from the root of the workspace, with `text` piped to it.
    pub fn piped(&self, args: &[&str], text: &str) -> Said {
        self.ended(bin().current_dir(&self.root).args(args).write_stdin(text))
    }

    fn ended(&self, run: &mut assert_cmd::Command) -> Said {
        let out = run.env("HOME", self.dir.path()).output().unwrap();
        Said {
            out:  String::from_utf8(out.stdout).unwrap(),
            err:  String::from_utf8(out.stderr).unwrap(),
            code: out.status.code(),
        }
    }

    /// The entries of the content repository, by name.
    pub fn entries(&self) -> Vec<String> {
        entries_at(&self.root)
    }
}

/// The entries of the content repository at `root`, by name, a file half written among them.
pub fn entries_at(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(root.join(".data/summaries"))
        .into_iter()
        .flatten()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// A text of exactly `bytes` bytes, in lines.
pub fn text_of(bytes: usize) -> String {
    let mut text: String = (1 ..= bytes / 10).map(|i| format!("line {i}\n")).collect();
    text.truncate(bytes);
    while text.len() < bytes {
        text.push('x');
    }
    text
}
