//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma agent regen` and `homma surface write` share the project's local
//! settings through the one place writer, so each leaves what the other
//! wrote, in either order.

mod support;

use std::path::Path;

use support::bin;
use support::seats::{put, run_git, text};
use support::surface::{config, over, present};

/// A hook row of the project place, committed into the fixture's manifest.
const PROJECT_ROW: &str = "\n[[agent.hooks.PreToolUse]]\nplace = \"project\"\nmatcher = \
                           \"Edit\"\nrun = \"scripts/guard\"\n";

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

/// `homma surface write` over the fixture.
fn write(root: &Path) -> std::process::Output {
    over(root, &["write"])
}

/// The project's local settings, parsed.
fn local(root: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(root.join(".claude/settings.local.json")).unwrap())
        .unwrap()
}

/// Whether `local` registers the wrapper of the project row.
fn registers_the_row(local: &serde_json::Value) -> bool {
    local["hooks"]["PreToolUse"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|g| g["hooks"].as_array().into_iter().flatten())
        .any(|h| {
            h["command"]
                .as_str()
                .is_some_and(|c| c.contains(".claude/hooks/_declared--PreToolUse--"))
        })
}

#[test]
fn the_regen_and_a_surface_write_in_either_order_leave_both() {
    type Step = fn(&Path) -> std::process::Output;
    for (first, second) in [(regen as Step, write as Step), (write, regen)] {
        let d = present();
        let manifest = d.path().join("homma.toml");
        let mut text_of = std::fs::read_to_string(&manifest).unwrap();
        text_of.push_str(PROJECT_ROW);
        std::fs::write(&manifest, text_of).unwrap();
        put(d.path(), "scripts/guard", "#!/bin/sh\nexit 0\n");
        std::fs::set_permissions(
            d.path().join("scripts/guard"),
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .unwrap();
        run_git(d.path(), &["add", "."]);
        run_git(d.path(), &["commit", "-q", "-m", "a project row"]);
        for step in [first, second] {
            let out = step(d.path());
            assert!(out.status.success(), "{}", text(&out));
        }
        let held = local(d.path());
        assert!(registers_the_row(&held), "{held}");
        assert_eq!(held["greeting"], "hello", "{held}");
        let user = support::surface::user(d.path());
        assert!(user["hooks"]["SessionStart"].is_array(), "{user}");
        let before = std::fs::metadata(d.path().join(".claude/settings.local.json")).unwrap();
        for step in [first, second] {
            let out = step(d.path());
            assert!(out.status.success(), "{}", text(&out));
        }
        let after = std::fs::metadata(d.path().join(".claude/settings.local.json")).unwrap();
        assert_eq!(
            std::os::unix::fs::MetadataExt::ino(&before),
            std::os::unix::fs::MetadataExt::ino(&after),
            "a second run of both replaced the local settings"
        );
    }
}
