//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A start's removals, each run by a copy of the built engine in a sandbox of its own: a temporary
//! directory holding the copy, its home, its configuration directory and its search path, and the
//! content repository and the roots a removal may reach beside them.

#![cfg(target_os = "linux")]

mod support;

use support::removals::Sandbox;

// Fails where the child's verb is listed by the help of homma or of `homma start`.
#[test]
fn removal_s_child_verb_is_in_no_help() {
    let sandbox = Sandbox::new();
    for args in [&["--help"][..], &["start", "--help"]] {
        let out = sandbox.run(&sandbox.home, args, &[]);
        let text = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(0), "{args:?}: {text}");
        assert!(
            text.contains("wait") || text.contains("start"),
            "{args:?} printed a help: {text}"
        );
        assert!(
            !text.contains("removal"),
            "{args:?} names the child's verb: {text}"
        );
    }
}
