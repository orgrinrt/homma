//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma start`. With no verb, a start is run, its payload on the input.

use kolli::{One, Optional, Switch, Text, Value, command, flag, operand};

use crate::cli::shared::ToolVerb;
use crate::cli::values::Descriptor;

flag! {
    /// A name no role row answers refuses the bind naming the roles there are.
    alone pub StartRole: Value<Text> = "role",
    "The role to bind, over the variable and the key, as `seat bind` takes it"
}

flag! { pub Plant: Switch = "plant", "Plant a fault of each rule over the live rows, in memory only" }

flag! {
    pub AsText: Switch = "text",
    "Read the prompt as the text on the input itself, where the host runs no event for it"
}

flag! {
    /// The prompt is read for a role only where this, the variable and the key name none.
    pub PromptRole: Value<Text> = "role",
    "The role to bind a session no start bound, over the variable and the key, as `seat bind` takes \
     it"
}

flag! {
    /// Held until this process holds the tree's run lock.
    pub Queue: Value<Descriptor> = "queue",
    "The open descriptor of the tree's queue lock a start hands on"
}

operand! { pub Named: Optional<Text> = "name", "a seat or a role, by id; none means the bound seat" }
operand! { pub FieldName: One<Text> = "name", "the name of the field" }
operand! { pub RemovalId: One<Text> = "id", "the removal row's id" }

command! {
    /// With no name, the bound seat's.
    pub Plan = "plan",
    "Print the order a seat's start runs where every step passes, one step a line by its id, and \
     write nothing" {
        flags: [],
        operands: [Named],
        sub: [],
    }
}

command! {
    /// A step that was current or reported passed. A removal that failed is 1 as a step is. A refusal
    /// at the surface, and a process of the steps that ended before them, are 2 as a refused bind is.
    pub Wait = "wait",
    "Block until the steps of the start end or wait on a prompt, print how they ended, and exit 0 where \
     every step passed, 1 where one failed, 2 where the start stopped, was refused or never \
     ran, 3 where they wait on a prompt" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    pub Show = "show", "Print the start record" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    /// Nothing and exit 0 where they pass, one line and exit 2 where they are held.
    pub Held = "held",
    "Whether the session's calls are held until its start has passed, answered from the start record \
     alone" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    /// The session's id against the record's, whether the calls are held, the steps of the record,
    /// the surface check in this environment, the agents directory and the check rows run again
    /// under the clone's run lock. One line a fault, printed and written beside the record: exit 0
    /// where it names nothing, 1 where it names anything, 2 where the tree has no start record. With
    /// `--plant`, a drift and a missing key of each miss rule are planted in its own memory over the
    /// live rows, and each must be named by the check.
    pub Rehearse = "rehearse", "The one check of a seat a session's agent runs inside a turn" {
        flags: [Plant],
        operands: [],
        sub: [],
    }
}

command! {
    /// Reads the prompt for the role of a session with no binding and for the fields the bound seat
    /// asks for, and accepts it where it binds the session or finds it bound and carries every
    /// field. A refused prompt exits 2 with one line and leaves the next to be read the same way;
    /// after an accepted one it prints nothing and exits 0 at once.
    pub Prompt = "prompt", "The host's prompt event, its payload on the input" {
        flags: [AsText, PromptRole],
        operands: [],
        sub: [],
    }
}

command! {
    pub Field = "field",
    "Print a field the accepted prompt carried, and exit 1 where it carried none by that name" {
        flags: [],
        operands: [FieldName],
        sub: [],
    }
}

command! {
    /// Called by a start in a process of its own.
    unlisted pub Run = "run",
    "Run the steps the tree's record holds pending, one at a time, each taken from the record before \
     it runs" {
        flags: [Queue],
        operands: [],
        sub: [],
    }
}

command! {
    /// Reads its row from the binding record and the tree from the variable the process of the steps
    /// hands every child. Run by the process of the steps as a child of its own, under the removal's
    /// limit.
    unlisted pub Removal = "removal", "Take away the paths of one removal of the bound seat" {
        flags: [],
        operands: [RemovalId],
        sub: [],
    }
}

command! {
    /// Written into the record of the tree the process of the steps hands every child. Run by the
    /// process of the steps as a child of its own, under `[start] found_seconds`.
    unlisted pub Found = "found",
    "List the entries found directly in each root a removal may reach that no removal and no keep of \
     the bound seat names" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    /// Reads the host's payload on the input, binds the session to its seat where the source binds,
    /// writes and checks the surface of the seat, and hands each reported miss on once. Every
    /// refusal is written into the start record before the exit.
    pub Start = "start", "What runs when a session begins" {
        flags: [StartRole],
        operands: [ToolVerb],
        sub: [Plan, Wait, Show, Held, Rehearse, Prompt, Field, Run, Removal, Found],
    }
}
