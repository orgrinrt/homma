//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A repository whose pinned branch has moved on from its lock, over the one [`Placed`] makes, with
//! scripts standing in for git, cargo and rustc, so nothing is built and no network is asked.

use std::process::Command;

use crate::placed::{Placed, REV};

/// What the stand-in engine prints, by which a run is seen to have reached it.
pub const REACHED: &str = "the engine of the lock";
/// The head the branch has moved on to.
pub const HEAD: &str = "89abcdef0123456789abcdef0123456789abcdef";

/// A repository pinned to the branch `dev`, locked to the commit whose engine is kept, with git,
/// cargo and rustc replaced on the path and each call of them recorded in `calls`.
///
/// An install of cargo's is refused. While `hold-cargo` is there it is under way instead, and says
/// so by `at-cargo`; a call of rustc has `hold-rustc` and `at-rustc` in the same way.
pub struct Moved(pub Placed);

impl Moved {
    pub fn new() -> Moved {
        let placed = Placed::new(&format!("#!/bin/sh\necho '{REACHED}'\n"), "");
        let url = "https://example.invalid/homma.git";
        let write = |at: &str, text: String| std::fs::write(placed.path(at), text).unwrap();
        write(
            "repo/homma.toml",
            format!("homma_branch = \"dev\"\nhomma_git = \"{url}\"\n"),
        );
        write(
            "repo/homma.lock",
            format!("form = \"branch\"\nvalue = \"dev\"\nurl = \"{url}\"\ncommit = \"{REV}\"\n"),
        );
        std::fs::create_dir(placed.path("path")).unwrap();
        let here = placed.path("");
        let here = here.display();
        let held = |name: &str| {
            format!(
                "if [ -e '{here}/hold-{name}' ]; then : > '{here}/at-{name}'; fi\n\
                 while [ -e '{here}/hold-{name}' ]; do sleep 0.05; done"
            )
        };
        for (name, does) in [
            (
                "git",
                format!(
                    "case \"$*\" in *ls-remote*) printf '{HEAD}\\trefs/heads/dev\\n'; exit;; esac\n\
                     PATH=\"${{PATH#*:}}\" exec git \"$@\""
                ),
            ),
            (
                "cargo",
                format!(
                    "case \"$1\" in --version) echo 'cargo 1.0.0'; exit;; esac\n\
                     if [ \"$1\" = install ]; then\n{}\nfi\nexit 101",
                    held("cargo")
                ),
            ),
            ("rustc", format!("{}\necho 'rustc 1.0.0'", held("rustc"))),
        ] {
            homma_fixture::script(
                &placed.path("path").join(name),
                &format!("#!/bin/sh\necho \"{name} $*\" >> '{here}/calls'\n{does}\n"),
                0o755,
            );
        }
        Moved(placed)
    }

    /// The launcher to be run here with `args`, the stand-ins first on its path.
    pub fn launcher(&self, args: &[&str]) -> Command {
        let mut path = vec![self.0.path("path")];
        path.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
        let mut launcher = self.0.launcher(args);
        launcher
            .env("PATH", std::env::join_paths(path).unwrap())
            .env("HOMMA_STATE", self.0.path("state"));
        launcher
    }
}
