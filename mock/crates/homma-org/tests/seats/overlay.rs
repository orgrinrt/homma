//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A layer of the manifest git does not track carries no guarded table: a hook
//! row of the user place, `[surface] lists`, or a declaration of one of
//! homma's kinds, each refused by name; the same text tracked is read.

use homma_org::seats::{self, Content};

const MANIFEST: &str = "[workspace]\nname = \"w\"\n";

/// The overlay check's lines over one more layer, tracked or not.
fn overlay(text: &str, tracked: bool) -> Vec<String> {
    let d = tempfile::tempdir().unwrap();
    let content = Content::new(d.path(), vec![
        ("homma.toml".into(), MANIFEST.into()),
        ("homma.local.toml".into(), text.into()),
    ]);
    let untracked: Vec<String> = if tracked { Vec::new() } else { vec!["homma.local.toml".into()] };
    seats::overlay_check(&content, &untracked)
        .iter()
        .map(|r| r.line().to_string())
        .collect()
}

#[test]
fn an_untracked_layer_carrying_a_guarded_table_is_refused_by_name_and_tracked_it_is_read() {
    let guarded = [
        (
            "a hook row of the user place",
            "[[hooks.PreToolUse]]\nrun = \"scripts/guard\"\nplace = \"user\"\n",
        ),
        (
            "[surface] lists",
            "[surface]\nlists = { allow = \"lists/allow.txt\" }\n",
        ),
        (
            "a declaration of one of homma's kinds",
            "[[registry.namespace]]\nkey = \"seat\"\n\n[[registry.namespace.field]]\nname = \
             \"note\"\ntype = \"string\"\n",
        ),
    ];
    for (what, text) in guarded {
        let lines = overlay(text, false);
        assert_eq!(lines.len(), 1, "{what}: {lines:?}");
        assert!(lines[0].contains("`homma.local.toml`"), "{what}: {lines:?}");
        assert_eq!(overlay(text, true), Vec::<String>::new(), "{what} tracked");
    }
}

#[test]
fn an_untracked_layer_declaring_homma_s_kind_in_a_spelling_the_registry_folds_is_refused() {
    for key in ["Seat", "seat-class", "SEAT_CLASS", "Role"] {
        let text = format!(
            "[[registry.namespace]]\nkey = \"{key}\"\n\n[[registry.namespace.field]]\nname = \
             \"note\"\ntype = \"string\"\n"
        );
        let lines = overlay(&text, false);
        assert_eq!(lines.len(), 1, "{key}: {lines:?}");
        assert!(lines[0].contains("`homma.local.toml`"), "{key}: {lines:?}");
    }
}

#[test]
fn an_untracked_layer_carrying_the_roots_the_floor_programs_or_the_catalogue_is_refused_by_name() {
    // Mutation: a check that reads none of the five leaves each case with no line; one that refuses
    // an `unset` by its text, and not by the first level of its path, refuses `orgs.x` below.
    let guarded = [
        (
            "`[start] removal_roots`",
            "[start]\nremoval_roots = [\"~/cache\"]\n",
        ),
        (
            "`[start] floor_programs`",
            "[start]\nfloor_programs = [\"git\"]\n",
        ),
        ("`[org]`", "[org.oz]\nrole = \"king\"\nhandle = \"oz\"\n"),
        ("`[offices]`", "[offices.watch]\nping = \"a\"\n"),
        (
            "an `unset` of a path under `[org]`",
            "unset = [\"tools.dashboard\", \"org.oz\"]\n",
        ),
        ("an `unset` of a path under `[org]`", "unset = [\"org\"]\n"),
        (
            "an `unset` of a path under `[offices]`",
            "unset = [\"offices.watch.ping\"]\n",
        ),
    ];
    for (what, text) in guarded {
        let lines = overlay(text, false);
        assert_eq!(lines.len(), 1, "{what}: {lines:?}");
        assert!(
            lines[0].contains("`homma.local.toml`") && lines[0].contains(what),
            "{what}: {lines:?}"
        );
        assert_eq!(overlay(text, true), Vec::<String>::new(), "{what} tracked");
    }
}

#[test]
fn an_untracked_layer_unsetting_the_roots_the_floor_programs_or_start_whole_is_refused_by_name() {
    // Mutation: a check that refuses the setting of these keys and reads no `unset` of them leaves
    // each case with no line; one that refuses by the first level of the path alone refuses the
    // neighbour in the next test; one that reads one key only leaves the other two cases bare.
    let guarded = [
        (
            "an `unset` of `[start] removal_roots`",
            "unset = [\"start.removal_roots\"]\n",
        ),
        (
            "an `unset` of `[start] floor_programs`",
            "unset = [\"start.floor_programs\"]\n",
        ),
        (
            "an `unset` of `[start]` whole",
            "unset = [\"tools.dashboard\", \"start\"]\n",
        ),
    ];
    for (what, text) in guarded {
        let lines = overlay(text, false);
        assert_eq!(lines.len(), 1, "{what}: {lines:?}");
        assert!(
            lines[0].contains("`homma.local.toml`") && lines[0].contains(what),
            "{what}: {lines:?}"
        );
        assert_eq!(overlay(text, true), Vec::<String>::new(), "{what} tracked");
    }
}

#[test]
fn an_untracked_layer_may_carry_the_neighbours_of_the_roots_and_of_the_catalogue() {
    // The catalogue's neighbours name no identity, and a limit is no grant. Mutation: refusing the
    // whole `[start]` table, or any `unset`, refuses these.
    for text in [
        "[start]\nfound_seconds = 4\ncall_seconds = 3\n",
        "unset = [\"start.found_seconds\", \"start.call_seconds\"]\n",
        "unset = [\"starts.x\", \"startup\"]\n",
        "[lease]\nttl_seconds = 30\n",
        "[paths]\nidentities = \"x\"\n",
        "[search]\npresets = [\"a\"]\n",
        "unset = [\"tools.dashboard\"]\n",
        "unset = [\"orgs.x\", \"office.x\"]\n",
        "[org]\n",
    ] {
        assert_eq!(overlay(text, false), Vec::<String>::new(), "{text}");
    }
}

#[test]
fn an_untracked_layer_may_carry_the_role_a_hook_row_of_the_project_and_its_own_kinds() {
    for text in [
        "[session]\nrole = \"coordinator\"\n",
        "[[hooks.PreToolUse]]\nrun = \"scripts/guard\"\n",
        "[[hooks.PreToolUse]]\nrun = \"scripts/guard\"\nplace = \"project\"\n",
        "[[registry.namespace]]\nkey = \"task\"\n\n[[registry.namespace.field]]\nname = \
         \"description\"\ntype = \"string\"\n",
    ] {
        assert_eq!(overlay(text, false), Vec::<String>::new(), "{text}");
    }
}
