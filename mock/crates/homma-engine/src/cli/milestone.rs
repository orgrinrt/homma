//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma milestone`: one record, the steps that write it and four reports.

use kolli::{One, Optional, Switch, Text, command, flag, operand};

use crate::cli::shared::ToolVerb;
use crate::cli::values::Size;

flag! {
    pub Tag: Switch = "tag",
    "Also make the annotated tag `milestone/<n>` here, for where a push of tags works"
}
flag! {
    pub Conflicts: Switch = "conflicts",
    "Name the files in conflict under each branch, and not only their count"
}

operand! { pub RepoName: One<Text> = "repo", "the repository's directory name under the workspace root" }
operand! { pub Sha: Optional<Text> = "sha", "a commit the trunk contains that contains the freeze" }
operand! { pub MarkSha: One<Text> = "sha", "a commit the trunk contains" }
operand! {
    pub Number: Optional<Size> = "n", "one milestone by its number, every one where none is given"
}
operand! { pub BaseSha: One<Text> = "base", "the commit the range begins from" }
operand! { pub HeadSha: One<Text> = "head", "the commit the range ends at" }

command! {
    pub Base = "base", "Print the sha the current milestone began from, the last tip" {
        flags: [],
        operands: [RepoName],
        sub: [],
    }
}

command! {
    /// Its base is the last tip, its freeze the trunk's tip now. Writes `.homma/milestones.toml`,
    /// committing nothing.
    pub Freeze = "freeze", "Open the next milestone" {
        flags: [],
        operands: [RepoName],
        sub: [],
    }
}

command! {
    pub Pin = "pin", "Set the open milestone's head, the trunk's tip where no sha is given" {
        flags: [],
        operands: [RepoName, Sha],
        sub: [],
    }
}

command! {
    pub Mark = "mark",
    "Close the open milestone at a sha, or record one with no steps before it, in \
     `.homma/milestones.toml`, committing nothing" {
        flags: [Tag],
        operands: [RepoName, MarkSha],
        sub: [],
    }
}

command! {
    pub Show = "show", "The recorded milestones with the epoch and review range of each" {
        flags: [],
        operands: [RepoName, Number],
        sub: [],
    }
}

command! {
    pub Partition = "partition", "The range split by crate and by document, with changed lines each" {
        flags: [],
        operands: [RepoName, BaseSha, HeadSha],
        sub: [],
    }
}

command! {
    pub StandIns = "stand-ins",
    "Every FIXME, relaxed assertion and marked stand-in the range added" {
        flags: [],
        operands: [RepoName, BaseSha, HeadSha],
        sub: [],
    }
}

command! {
    pub Branches = "branches",
    "Every branch the trunk does not contain, with its changed lines, its conflicts against the \
     trunk and its call" {
        flags: [Conflicts],
        operands: [RepoName],
        sub: [],
    }
}

command! {
    pub Milestone = "milestone",
    "The milestone: where the current one began, and what the range since holds: its review \
     partitions, the stand-ins it added and the branches the trunk does not yet contain" {
        flags: [],
        operands: [ToolVerb],
        sub: [Base, Freeze, Pin, Mark, Show, Partition, StandIns, Branches],
    }
}
