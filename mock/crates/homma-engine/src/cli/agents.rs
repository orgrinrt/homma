//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma agents`.

use kolli::{Optional, Text, Value, command, flag, operand};

use crate::cli::shared::ToolVerb;
use crate::cli::values::FilePath;

flag! {
    pub Against: Value<FilePath> = "against",
    "Compare the generated files with this directory instead of writing them"
}

operand! {
    pub Seat: Optional<Text> = "seat",
    "a seat or a role whose files are compared; none means the bound seat"
}

command! {
    pub List = "list", "Every persona, and the sentence saying when to reach for it" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    /// One a class with an agent facet that the seat may dispatch or whose facet its main thread
    /// runs, from the template the class names. A session with no binding is given none.
    ///
    /// Each generated file is rewritten whole, so editing one by hand loses the edit on the next
    /// run. A template no class names is reported and not generated; a generated file the bound seat
    /// is not given, or whose template is gone, is taken away where the generation wrote it and
    /// otherwise named and left where it is.
    ///
    /// With `--against <dir>` nothing is written: the files the bound seat is given, or those of the
    /// seat or role named, are compared with the agent files of the directory, which lies under the
    /// workspace root or the host's config directory. One line each file that differs, `missing`
    /// where the seat is given it and the directory lacks it, or `extra` where the seat is not given
    /// it, an identity's definition not counted extra, no text of a file printed; a file whose name
    /// does not end in `.md` or begins with a dot is not compared. With no binding and no seat
    /// named, every file of the directory is `extra`. Exit 1 where any line is printed, 0 with
    /// nothing printed where the two are equal.
    pub Render = "render", "Generate the agent files of the bound seat" {
        flags: [Against],
        operands: [Seat],
        sub: [],
    }
}

command! {
    /// One persona is one file, authored as `.shared/agents/<name>.md.tmpl` and generated into
    /// `.claude/agents/<name>.md`. The name it declares is its filename, or it is refused.
    pub Agents = "agents",
    "The personas a session can dispatch: what is authored, and generating them" {
        flags: [],
        operands: [ToolVerb],
        sub: [List, Render],
    }
}
