//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma rules`.

use kolli::{One, Switch, Text, command, flag, operand};

use crate::cli::shared::{
    At,
    ModeBodyMax,
    ModePrefix,
    Modes,
    NoEffort,
    PrinciplePrefix,
    PrincipleTitle,
    Principles,
    Role,
    ToolVerb,
};

flag! {
    pub All: Switch = "all",
    "Every role row and a session of no role, at each place, one line each"
}

operand! { pub Query: One<Text> = "query", "subjects, separated by commas or spaces" }

command! {
    /// For a caller who does not know the filename and would not think to look for it: ask the
    /// subject, get the governing set. Matches the topics a rule declares, not its body, which is
    /// what `find` is for.
    ///
    /// `homma rules about "writing, readme, public"`
    pub About = "about", "Which rules govern a subject" {
        flags: [],
        operands: [Query],
        sub: [],
    }
}

command! {
    /// Writes `.claude/rules/<name>.md` per rule the session loads, and removes a card an earlier
    /// run wrote for a rule this session does not load. The role is the one the binding record
    /// names; a session no start bound takes every role.
    pub Render = "render", "Generate the cards a session loads, from the authored templates" {
        flags: [Role, At, Principles, PrinciplePrefix, PrincipleTitle],
        operands: [],
        sub: [],
    }
}

command! {
    /// One row a kind, the cards, the principles, the skills and the modes, each item with its
    /// bytes. With `--all`, the count and bytes of each kind for each role row and a session of no
    /// role, at each place, instead. The skills are read where `skills render` reads them, and the
    /// modes by the options it takes.
    pub Load = "load", "What a session loads, of every corpus, with sizes" {
        flags: [
            Role, At, Principles, PrinciplePrefix, PrincipleTitle, Modes, ModePrefix, ModeBodyMax,
            NoEffort, All
        ],
        operands: [],
        sub: [],
    }
}

command! {
    /// Rules are injected into every session the workspace runs, sub-agents included, so their size
    /// is paid before any work starts. Each is authored under `.shared/rules/` as one template: the
    /// meta as frontmatter, then the card, then a marker, then the elaboration. The card a session
    /// loads is that prefix, generated.
    pub Rules = "rules", "The workspace's own rule corpus: what governs a subject, and the cards" {
        flags: [],
        operands: [ToolVerb],
        sub: [About, Render, Load],
    }
}
