//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What `homma release auth` hands the tool that keeps a credential, through the binary, with a
//! stand-in for that tool and nothing else on the path: no keychain is read, no registry is asked
//! and no browser can start.
#![cfg(unix)]

mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use support::{bin, minimal_config_toml};

/// A `gh` that is logged in nowhere, and writes down the program its login would open a page with.
fn stand_in(dir: &Path, seen: &Path) {
    let gh = dir.join("gh");
    let text = format!(
        "#!/bin/sh\n[ \"$2\" = login ] || exit 1\nprintf '%s' \"${{GH_BROWSER-unset}}\" > '{}'\n",
        seen.display()
    );
    std::fs::write(&gh, text).unwrap();
    std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// The program the login was run to open a page with, after `homma release auth <args>`.
fn browser_after(args: &[&str]) -> String {
    let dir = tempfile::tempdir().unwrap();
    let cfg = dir.path().join("homma.toml");
    std::fs::write(&cfg, minimal_config_toml()).unwrap();
    let programs = dir.path().join("programs");
    std::fs::create_dir(&programs).unwrap();
    let seen = dir.path().join("seen");
    stand_in(&programs, &seen);
    bin()
        .env("PATH", &programs)
        .env_remove("GH_BROWSER")
        .args(["-c", cfg.to_str().unwrap(), "release", "auth"])
        .args(args)
        .write_stdin("")
        .assert()
        .failure();
    std::fs::read_to_string(&seen).unwrap_or_else(|e| panic!("{args:?} ran no login: {e}"))
}

#[test]
fn the_no_browser_of_fix_and_of_the_group_reaches_the_flow_of_gh() {
    for (args, browser) in [
        (&["fix", "github", "--no-browser"][..], "echo"),
        (&["fix", "github"], "unset"),
        (&["--no-browser"], "echo"),
        (&[], "unset"),
    ] {
        assert_eq!(browser_after(args), browser, "{args:?}");
    }
}
