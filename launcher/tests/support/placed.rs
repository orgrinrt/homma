//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A temporary repository that pins an engine by a built file, and the built
//! launcher run over it with nothing built and no network asked.
//!
//! The engine is a script standing in for one, named by a row of
//! `homma.local.toml` with a `file:` address and its digest. The pin is a full
//! `homma_rev`, which is its own commit and asks no remote.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The commit the pin names and the row is of. No remote holds it, and none is
/// asked.
pub const REV: &str = "0123456789abcdef0123456789abcdef01234567";

/// The repository with the stand-in engine and its row, and the person's
/// directories beside it.
pub struct Placed {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

/// The sha256 of the file at `path`, in lowercase hex.
fn sha256_of(path: &Path) -> String {
    let out = Command::new("sha256sum")
        .arg(path)
        .output()
        .expect("sha256sum runs");
    assert!(
        out.status.success(),
        "sha256sum failed on {}",
        path.display()
    );
    String::from_utf8(out.stdout)
        .unwrap()
        .split_whitespace()
        .next()
        .expect("sha256sum printed a digest")
        .to_string()
}

impl Placed {
    /// A repository whose engine is the script `engine` and whose `homma.toml`
    /// is the pin and then `engine_keys`, the engine's own part of the manifest.
    pub fn new(engine: &str, engine_keys: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for d in ["repo", "home", "cache", "cfg"] {
            std::fs::create_dir(root.join(d)).unwrap();
        }
        // The script is never run from here: the launcher copies it into its
        // cache and runs the copy, so this process never holds open a file that
        // runs.
        let file = root.join("engine");
        std::fs::write(&file, engine).unwrap();
        std::fs::write(
            root.join("repo/homma.toml"),
            format!(
                "homma_rev = \"{REV}\"\nhomma_git = \"https://example.invalid/homma.git\"\n{engine_keys}"
            ),
        )
        .unwrap();
        std::fs::write(
            root.join("repo/homma.local.toml"),
            format!(
                "[homma_built.{target}]\nrev = \"{REV}\"\nurl = \"file://{file}\"\nsha256 = \
                 \"{sha256}\"\n",
                target = renki::TARGET,
                file = file.display(),
                sha256 = sha256_of(&file),
            ),
        )
        .unwrap();
        Self {
            _dir: dir,
            root,
        }
    }

    /// What is at `at` beside the repository, which is `repo`, and the person's
    /// `cfg`.
    pub fn path(&self, at: &str) -> PathBuf {
        self.root.join(at)
    }

    /// The built launcher to be run in the repository with `args`, its
    /// environment all of this fixture's.
    pub fn launcher(&self, args: &[&str]) -> Command {
        let mut launcher = Command::new(env!("CARGO_BIN_EXE_homma"));
        launcher
            .args(args)
            .current_dir(self.path("repo"))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap())
            .env("HOME", self.path("home"))
            .env("HOMMA_CACHE", self.path("cache"))
            .env("HOMMA_CONFIG", self.path("cfg"))
            .env("HOMMA_NO_SELF_UPDATE", "1")
            .stdin(std::process::Stdio::null());
        launcher
    }
}

/// How a run ended and what it said.
pub fn said(out: &Output) -> String {
    format!(
        "exit {:?}\nstdout: {}\nstderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}
