//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A sandbox for the tests of a start's removals: one temporary directory holding a copy of the
//! built engine, a home, a configuration directory and a search path of its own, and the content
//! repository beside them. Every run of the copy is handed those as its home, its configuration
//! directory, its working directory and its search path, and asserts before it runs that each lies
//! under the temporary directory, so no removal a test runs can reach a path outside it.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The programs the search path of the sandbox holds, each a link to the machine's own.
const PROGRAMS: [(&str, &str); 2] = [("git", "/usr/bin/git"), ("sh", "/bin/sh")];

/// One temporary directory and the places of a removal test under it.
pub struct Sandbox {
    /// The temporary directory every place lies under; dropped, it takes them all away.
    pub dir:    tempfile::TempDir,
    /// Its path, resolved.
    pub base:   PathBuf,
    /// The copy of the built engine.
    pub engine: PathBuf,
    /// The home.
    pub home:   PathBuf,
    /// The configuration directory, the host's and the variables' alike.
    pub config: PathBuf,
    /// The one directory of the search path.
    pub path:   PathBuf,
}

impl Sandbox {
    /// A new sandbox: the built engine copied in, a home, a configuration directory and a search
    /// path holding links to the programs a start needs.
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().canonicalize().unwrap();
        let engine = base.join("engine").join("homma-engine");
        let home = base.join("home");
        let config = base.join("config");
        let path = base.join("path");
        for made in [engine.parent().unwrap(), &home, &config, &path] {
            std::fs::create_dir_all(made).unwrap();
        }
        let built = assert_cmd::cargo::cargo_bin("homma-engine");
        std::fs::copy(&built, &engine).unwrap();
        for (name, target) in PROGRAMS {
            std::os::unix::fs::symlink(target, path.join(name)).unwrap();
        }
        Self {
            dir,
            base,
            engine,
            home,
            config,
            path,
        }
    }

    /// Whether `path` lies under the sandbox, by its levels as written.
    pub fn holds(&self, path: &Path) -> bool {
        path.starts_with(&self.base) && !path.components().any(|c| c.as_os_str() == "..")
    }

    /// The copy of the engine run with `args` from `cwd`, with the sandbox's home, configuration
    /// directory and search path and nothing else of the test's environment but what `vars` adds.
    /// Every one of them is asserted to lie under the sandbox before it runs.
    pub fn engine(&self, cwd: &Path, args: &[&str], vars: &[(&str, &Path)]) -> Command {
        for place in [&self.engine, &self.home, &self.config, &self.path, &cwd.to_path_buf()] {
            assert!(
                self.holds(place),
                "{} lies outside the sandbox",
                place.display()
            );
        }
        for (name, value) in vars {
            assert!(
                self.holds(value),
                "{name} names {} outside the sandbox",
                value.display()
            );
        }
        let mut cmd = Command::new(&self.engine);
        cmd.env_clear()
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", &self.config)
            .env("CLAUDE_CONFIG_DIR", &self.config)
            .env("PATH", &self.path)
            .args(args)
            .current_dir(cwd);
        for (name, value) in vars {
            cmd.env(name, value);
        }
        cmd
    }

    /// The output of [`Self::engine`] run to its end.
    pub fn run(&self, cwd: &Path, args: &[&str], vars: &[(&str, &Path)]) -> Output {
        self.engine(cwd, args, vars).output().unwrap()
    }
}
