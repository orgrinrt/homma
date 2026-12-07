//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The place writer's lock is on the place's directory, so a run leaves no
//! file of homma's beside a place or the shared file, and a clone stays clean.

mod support;

use std::collections::BTreeSet;
use std::path::Path;

use support::bin;
use support::seats::{put, run_git, text};
use support::surface::{config, over, present};

/// What a clone ignores of what homma writes into it: the project's local
/// settings, the wrappers, the rendered index of identities at its default
/// path, and the host's config directory of the fixture.
const IGNORED: &str =
    "/.claude/settings.local.json\n/.claude/hooks/\n/.shared/.index/\n/host-config/\n";

/// The names directly in `dir`.
fn names(dir: &Path) -> BTreeSet<String> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

/// `homma agent regen` over the fixture, its manifest's own rows only.
fn regen(root: &Path) -> std::process::Output {
    bin()
        .arg("--config")
        .arg(root.join("homma.toml"))
        .args(["agent", "regen", "--skip-cargo-mock", "--skip-configs", "--skip-surfaces"])
        .env("CLAUDE_CONFIG_DIR", config(root))
        .output()
        .unwrap()
}

#[test]
fn a_regen_and_a_write_leave_no_file_of_homma_s_beside_a_place_and_the_clone_clean() {
    let d = present();
    put(d.path(), ".gitignore", IGNORED);
    put(d.path(), ".claude/settings.json", "{ \"ownKey\": 1 }\n");
    run_git(d.path(), &["add", "."]);
    run_git(d.path(), &[
        "commit",
        "-qm",
        "what the clone ignores and its shared file",
    ]);
    for run in [regen(d.path()), over(d.path(), &["write"]), regen(d.path())] {
        assert!(run.status.success(), "{}", text(&run));
        assert_eq!(
            run_git(d.path(), &[
                "status",
                "--porcelain",
                "--untracked-files=all"
            ]),
            "",
            "the clone is clean"
        );
        assert_eq!(
            names(&config(d.path())),
            BTreeSet::from(["homma".to_string(), "settings.json".to_string()]),
            "beside the user settings"
        );
        let claude = names(&d.path().join(".claude"));
        assert!(
            claude
                .iter()
                .all(|n| ["settings.json", "settings.local.json", "hooks"].contains(&n.as_str())),
            "beside the project's local settings and the shared file: {claude:?}"
        );
    }
}
