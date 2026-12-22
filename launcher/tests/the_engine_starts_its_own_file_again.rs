//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The file the launcher placed and ran starts itself again from an empty directory.
//!
//! The engine runs commands of its own as children by its own executable, one of
//! them, `homma oneshot`, in an empty directory with a key in its environment.
//! For that the launcher owes three things: the file it runs is still there
//! under the path it was started by, that path is absolute, and the environment
//! it hands on holds the variable. Held here is that a repository that pins an
//! engine by a built file has all three with nothing built, and that asking
//! `homma` of the path in that directory instead would be refused.
//!
//! The engine is a script standing in for one, whose own file is `$0`. That the
//! engine itself starts its own file for that command is a test of the engine's.

#[path = "support/placed.rs"]
mod placed;

use std::process::{Command, Output};

use placed::{Placed, said};

/// A made-up value of the key's variable.
const MADE_UP: &str = "made-up-key-value";

/// The stand-in: under `summarise` it starts its own file again, from the empty
/// directory in `EMPTY`, with the words the engine gives that child; under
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

/// The repository, with an empty directory beside it and a `cargo` first on the
/// path, which a build would run and which writes down that it was asked.
struct Fixture(Placed);

fn fixture() -> Fixture {
    let placed = Placed::new(
        ENGINE,
        "\n[summary]\nenabled = true\nfirst = [\"homma\", \"oneshot\"]\n",
    );
    for at in ["empty", "bin"] {
        std::fs::create_dir(placed.path(at)).unwrap();
    }
    let cargo = placed.path("bin/cargo");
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
    Fixture(placed)
}

impl Fixture {
    /// The built launcher run in the directory `at` with `args` and the key's
    /// variable.
    fn run(&self, at: &str, args: &[&str]) -> Output {
        let path = std::env::var("PATH").unwrap();
        self.0
            .launcher(args)
            .current_dir(self.0.path(at))
            .env("PATH", format!("{}:{path}", self.0.path("bin").display()))
            .env("HOMMA_ONESHOT_KEY", MADE_UP)
            .env("EMPTY", self.0.path("empty"))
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
        assert!(out.status.success(), "{}", said(&out));
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            format!(
                "reached in {} with {MADE_UP}\n",
                f.0.path("empty").display()
            )
        );
    }
    assert!(!f.0.path("built").exists(), "a build was asked");
    // The control: the same words given to the launcher in that directory,
    // which is what a lookup on the path would run.
    let out = f.run("empty", &["oneshot", "--model", "m"]);
    assert!(!out.status.success() && out.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("no homma.toml found"),
        "{}",
        said(&out)
    );
}
