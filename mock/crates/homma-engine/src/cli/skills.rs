//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma skills`.

use kolli::command;

use crate::cli::shared::{At, ModeBodyMax, ModePrefix, Modes, NoEffort, Role, ToolVerb};

command! {
    pub List = "list", "Every skill, and the sentence saying when to reach for it" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    /// A `.md.tmpl` is rendered and loses that suffix; everything else is copied with its mode,
    /// since a skill's scripts are not prose. Each skill's generated directory is rewritten whole,
    /// so editing one by hand loses the edit on the next run.
    ///
    /// The modes the caller names are written as skills. Each skill keeps its `effort` key as
    /// written, unless `--no-effort` says a change of effort would not keep the cache: then every
    /// effort key is taken out and no mode skill is left.
    ///
    /// Only the skills and modes the session loads are written, by the role the binding record names
    /// or `--role` and by the place the cloud variable says or `--place`; one an earlier run wrote
    /// that the session now excludes is taken away.
    pub Render = "render", "Generate the tree a session finds, from the authored templates" {
        flags: [Role, At, Modes, ModePrefix, ModeBodyMax, NoEffort],
        operands: [],
        sub: [],
    }
}

command! {
    /// A skill's body is fetched on demand and costs a session nothing until it is. Its description
    /// is different: the listing carries every one of them on every session, so that is the field
    /// with a budget on it. Authored under `.shared/skills/`, generated into `.claude/skills/`.
    pub Skills = "skills", "The workspace's skills: what is authored, and the tree a session finds" {
        flags: [],
        operands: [ToolVerb],
        sub: [List, Render],
    }
}
