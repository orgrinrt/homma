//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! homma's own subcommands, read from the list the root command's declaration leaves behind.

use kolli::{Command, Described};

use super::super::doc::{Doc, Gathered, Kind, Verb};
use crate::cli::commands;

/// Whether a command is on its group's usage screen: the ones the engine runs as children of its
/// own are not, and are not found either.
fn listed(command: &&Described) -> bool {
    command.listed.get()
}

pub fn gather() -> Gathered {
    let mut docs = Vec::new();
    // `help` prints another command's screen and does nothing of its own to be found by.
    let help = <crate::cli::help::Help as Command>::NAME;
    for c in commands().iter().filter(listed).filter(|c| c.name != help) {
        let name = c.name;
        let mut d = Doc::new(Kind::Verb, name, &format!("homma {name}"), c.summary);
        for s in c.sub.iter().filter(listed) {
            d.verbs.push(Verb {
                name:    s.name.to_string(),
                summary: s.summary.to_string(),
                command: format!("homma {name} {}", s.name),
                example: false,
            });
        }
        docs.push(d);
    }
    Gathered {
        docs,
        gaps: Vec::new(),
    }
}
