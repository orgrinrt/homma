//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma surface write` over the lines of the calls a seat is given: a tool row's two lines are
//! written under `permissions.allow` on the host's shell tool, and a denial's lines under
//! `permissions.deny`.

mod support;

use support::seats::{run_git, seat, text};
use support::surface::{edit, over, present, user};

const TOOL: &str = "[[tool]]\nid = \"checks\"\ndescription = \"Checks.\"\nverb = [\"seat\", \
                    \"check\"]\nreach = \"host\"\n\n[[denial]]\nid = \"no_etc_write\"";

/// The fixture with the class `building` giving the tool row `checks` and `[start] shell_tool` set
/// to `Bash`, committed and the role bound again.
fn given() -> tempfile::TempDir {
    let d = present();
    let root = d.path();
    edit(
        root,
        "registry/classes.toml",
        "denies = [\"no_rm\"]",
        "denies = [\"no_rm\"]\ntools = [\"checks\"]",
    );
    edit(
        root,
        "registry/classes.toml",
        "[[denial]]\nid = \"no_etc_write\"",
        TOOL,
    );
    edit(
        root,
        "homma.toml",
        "[session]",
        "[start]\nshell_tool = \"Bash\"\n\n[session]",
    );
    run_git(root, &["commit", "-qam", "a tool row"]);
    let out = seat(root, None, &["bind"]);
    assert!(out.status.success(), "{}", text(&out));
    d
}

fn held(settings: &serde_json::Value, side: &str) -> Vec<String> {
    settings["permissions"][side]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|l| l.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

// Mutation that fails it: the place writer not setting the permission sides, which leaves both
// lists empty (failed with `Bash(homma seat check *) in []`).
#[test]
fn a_write_puts_a_tool_row_s_lines_in_allow_and_a_denial_s_lines_in_deny() {
    let d = given();
    let out = over(d.path(), &["write"]);
    assert!(out.status.success(), "{}", text(&out));
    let settings = user(d.path());
    let allow = held(&settings, "allow");
    let line = "Bash(homma seat check *)";
    assert!(allow.iter().any(|l| l == line), "{line} in {allow:?}");
    assert!(
        !allow.iter().any(|l| l == "Bash(homma seat check)"),
        "the one line matches the bare command: {allow:?}"
    );
    let deny = held(&settings, "deny");
    assert!(deny.iter().any(|l| l == "Bash(rm:*)"), "{deny:?}");
    assert!(
        !deny.iter().any(|l| l.contains("homma seat check")),
        "a tool row's line is no denial: {deny:?}"
    );
}
