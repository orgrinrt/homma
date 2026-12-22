//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The file the launcher placed and ran starts itself again from an empty directory.
//!
//! The engine runs modes of its own as children by its own executable, one of
//! them, `homma oneshot`, in an empty directory with a key in its environment.
//! For that the launcher owes three things: the file it runs is still there
//! under the path it was started by, that path is absolute, and the environment
//! it hands on holds the variable. Held here is that a repository that pins an
//! engine by a built file has all three with nothing built, and that asking
//! `homma` of the path in that directory instead would be refused.
//!
//! The engine is a script standing in for one, whose own file is `$0`. That the
//! engine itself starts its own file for that mode is a test of the engine's.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The commit the pin names and the row is of. No remote holds it, and none is
/// asked.
const REV: &str = "0123456789abcdef0123456789abcdef01234567";

/// A made-up value of the key's variable.
const MADE_UP: &str = "made-up-key-value";

/// The stand-in: under `summarise` it starts its own file again, from the empty
/// directory in `EMPTY`, with the words the engine gives its mode; under
/// `oneshot` it says it was reached, where it runs and what key it sees.
const ENGINE: &str = r#"#!/bin/sh
for word in "$@"; do
    case "$word" in
        summarise) cd "$EMPTY" && exec "$0" oneshot --model m ;;
        oneshot) echo "reached in $(pwd) with $HOMMA_ONESHOT_KEY"; exit 0 ;;
    esac
done
exit 9
"#;

struct Fixture {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

/// The sha256 of the file at `path`, in lowercase hex.
fn sha256_of(path: &Path) -> String {
    let out = Command::new("sha256sum").arg(path).output().unwrap();
    assert!(out.status.success());
    let said = String::from_utf8(out.stdout).unwrap();
    said.split_whitespace().next().unwrap().to_string()
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for at in ["repo", "home", "cache", "cfg", "empty", "bin"] {
        std::fs::create_dir(root.join(at)).unwrap();
    }
    let engine = root.join("engine");
    std::fs::write(&engine, ENGINE).unwrap();
    std::fs::write(
        root.join("repo/homma.toml"),
        format!(
            "homma_rev = \"{REV}\"\nhomma_git = \"https://example.invalid/homma.git\"\n\n\
             [summary]\nenabled = true\nfirst = [\"homma\", \"oneshot\"]\n"
        ),
    )
    .unwrap();
    std::fs::write(
        root.join("repo/homma.local.toml"),
        format!(
            "[homma_built.{}]\nrev = \"{REV}\"\nurl = \"file://{}\"\nsha256 = \"{}\"\n",
            renki::TARGET,
            engine.display(),
            sha256_of(&engine),
        ),
    )
    .unwrap();
    // A build would run this one, which writes down that it was asked.
    let cargo = root.join("bin/cargo");
    std::fs::write(
        &cargo,
        "#!/bin/sh\necho built >> \"$EMPTY/../built\"\nexit 1\n",
    )
    .unwrap();
    let marked = Command::new("chmod")
        .arg("+x")
        .arg(&cargo)
        .status()
        .unwrap();
    assert!(marked.success());
    Fixture {
        _dir: dir,
        root,
    }
}

impl Fixture {
    /// The built launcher run in the directory `at` with `args`, its
    /// environment all of this fixture's.
    fn run(&self, at: &str, args: &[&str]) -> Output {
        let path = std::env::var("PATH").unwrap();
        Command::new(env!("CARGO_BIN_EXE_homma"))
            .args(args)
            .current_dir(self.root.join(at))
            .env_clear()
            .env(
                "PATH",
                format!("{}:{path}", self.root.join("bin").display()),
            )
            .env("HOME", self.root.join("home"))
            .env("HOMMA_CACHE", self.root.join("cache"))
            .env("HOMMA_CONFIG", self.root.join("cfg"))
            .env("HOMMA_NO_SELF_UPDATE", "1")
            .env("HOMMA_ONESHOT_KEY", MADE_UP)
            .env("EMPTY", self.root.join("empty"))
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap()
    }
}

// Mutation: an engine started by a path relative to the repository, or an
// environment handed on without the variable, does not say the line.
#[test]
fn the_placed_engine_starts_its_own_file_again_from_an_empty_directory() {
    let f = fixture();
    // The first run places the file, and the second finds it placed.
    for _ in 0 .. 2 {
        let out = f.run("repo", &["summarise", "--brief", "b"]);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{err}");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            format!(
                "reached in {} with {MADE_UP}\n",
                f.root.join("empty").display()
            ),
            "{err}"
        );
    }
    assert!(!f.root.join("built").exists(), "a build was asked");
    // The control: the same words given to the launcher in that directory,
    // which is what a lookup on the path would run.
    let out = f.run("empty", &["oneshot", "--model", "m"]);
    assert!(!out.status.success() && out.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("no homma.toml found"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
