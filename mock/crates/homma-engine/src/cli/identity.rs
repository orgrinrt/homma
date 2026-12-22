//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma identity`.

use kolli::{Handed, Needed, One, Rest, Text, Value, command, flag, operand};

use crate::cli::bounds::NAMES;
use crate::cli::shared::ToolVerb;
use crate::cli::values::Minutes as MinutesValue;

flag! { pub Session: Needed<Text> = "session", "The session that will hold it, or holds it" }
flag! { pub Job: Needed<Text> = "job", "What it is held for: a role, a job, a track" }
flag! {
    pub Replaces: Value<Text> = "replaces", "The session a takeover replaces, which must be the holder"
}
flag! {
    pub Minutes: Value<MinutesValue> = "minutes",
    "How long it lasts; `[lease] minutes` when not given"
}

operand! { pub Names: Rest<Text, NAMES> = "name", "identities to render; every identity when empty" }
operand! { pub Name: One<Text> = "name", "the identity to be" }
operand! { pub Args: Handed = "arg", "arguments for `claude`" }
operand! {
    pub Address: One<Text> = "address", "the address, as a commit's author or committer carries it"
}
operand! { pub Handle: One<Text> = "handle", "the identity's handle" }

command! {
    /// A character file without a frontmatter block is an older persona and is not an identity. A
    /// memory outside `.shared`, or one that another identity already keeps, is refused, and so is a
    /// persona of the same name.
    pub Render = "render",
    "Generate the agent definition of each named identity, or of every one when none is named, into \
     `.claude/agents/<name>.md`, and link its memory at `.claude/agent-memory/<name>`" {
        flags: [],
        operands: [Names],
        sub: [],
    }
}

command! {
    /// Everything after the name goes to `claude` as it is; `HOMMA_CLAUDE` names another program.
    pub Launch = "launch", "Render an identity, then start a session as it with `claude --agent`" {
        flags: [],
        operands: [Name, Args],
        sub: [],
    }
}

command! {
    /// A plus tag on the local part is stripped first, since a sub-agent commits as its launcher
    /// with one.
    pub Match = "match",
    "Which agent of the catalogue an address belongs to: its handle and role, or exit 1 for an \
     address that is no agent's" {
        flags: [],
        operands: [Address],
        sub: [],
    }
}

command! {
    /// `agent regen` writes it too.
    pub Index = "index",
    "Write every agent address of the catalogue, with its handle and role, to `[paths] identities`, \
     for a hook that cannot afford to run homma" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    /// A live lease of another session is taken over only with `--replaces` naming that session; a
    /// lapsed one is taken over and the record says whose it was.
    pub Take = "take", "Hold an identity" {
        flags: [Session, Job, Replaces, Minutes],
        operands: [Handle],
        sub: [],
    }
}

command! {
    pub Renew = "renew", "Hold it longer, as the session that holds it" {
        flags: [Session, Minutes],
        operands: [Handle],
        sub: [],
    }
}

command! {
    pub Release = "release", "Let it go, as the session that holds it" {
        flags: [Session],
        operands: [Handle],
        sub: [],
    }
}

command! {
    pub Show = "show", "Who holds it, or that nobody does" {
        flags: [],
        operands: [Handle],
        sub: [],
    }
}

command! {
    /// Each verb reads the record from the trunk `[lease]` names and writes it back as a swap, read
    /// and decided again when another session's write landed first.
    pub Lease = "lease", "The lease: one session holds an identity at a time" {
        flags: [],
        operands: [],
        sub: [Take, Renew, Release, Show],
    }
}

command! {
    /// An identity is a character file in the hands directory, whose frontmatter names it (`name`,
    /// `role`, `memories`) and whose body is composed into the agent definition as written.
    pub Identity = "identity",
    "The identities a session can be launched as: generating their agent definitions, and starting a \
     session as one" {
        flags: [],
        operands: [ToolVerb],
        sub: [Render, Launch, Match, Index, Lease],
    }
}
