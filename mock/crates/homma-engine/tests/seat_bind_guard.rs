//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat bind` refuses a layer of the manifest git does not track that carries what a seat may
//! lose or who a session is: the directories a removal may reach, the programs a removal never
//! takes, a key under the catalogue's entries or the offices, and an `unset` of a path under either.
//! The neighbours of these pass, and the same text in a tracked layer is read.

mod support;

use support::seats::{content, put, record, seat, text};

/// The refusal a bind makes over an untracked layer holding `layer`, each of its lines.
fn bound_over(layer: &str) -> std::process::Output {
    let d = content(Some("coordinator"));
    put(
        d.path(),
        "homma.local.toml",
        // The layer comes first: a top-level key such as `unset` written after a table would
        // belong to that table.
        &format!("{layer}\n[session]\nrole = \"coordinator\"\n"),
    );
    let out = seat(d.path(), None, &["bind"]);
    // The fixture lives as long as the output is read: the record, where there is one, is read here.
    let _ = record(d.path());
    out
}

#[test]
fn a_bind_refuses_an_untracked_layer_carrying_each_of_the_five_by_name() {
    // Mutation: a check that reads none of the five binds on, with exit 0, and fails the first
    // assertion of its case; one that names no key fails the second.
    let cases = [
        (
            "`[start] removal_roots`",
            "[start]\nremoval_roots = [\"~/cache\"]\n",
        ),
        (
            "`[start] floor_programs`",
            "[start]\nfloor_programs = [\"git\"]\n",
        ),
        (
            "a key under `[org]`",
            "[org.oz]\nrole = \"king\"\nhandle = \"oz\"\n",
        ),
        ("a key under `[offices]`", "[offices.watch]\nping = \"a\"\n"),
        (
            "an `unset` of a path under `[org]`",
            "unset = [\"org.oz\"]\n",
        ),
        (
            "an `unset` of a path under `[offices]`",
            "unset = [\"offices.watch\"]\n",
        ),
    ];
    for (what, layer) in cases {
        let out = bound_over(layer);
        assert_eq!(out.status.code(), Some(1), "{what}: {}", text(&out));
        assert!(text(&out).contains(what), "{what}: {}", text(&out));
    }
}

#[test]
fn a_bind_passes_an_untracked_layer_carrying_the_neighbours() {
    // The control: a key that is no grant and a table no identity is answered from. Mutation: a
    // check that refuses the whole `[start]` table, or any `unset`, refuses them.
    for layer in ["[start]\nfound_seconds = 4\n", "unset = [\"tools.dashboard\"]\n"] {
        let out = bound_over(layer);
        assert_eq!(out.status.code(), Some(0), "{layer}: {}", text(&out));
    }
}
