//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma seat`.

use kolli::{One, Optional, Rest, Switch, Text, Value, command, flag, operand};

use crate::cli::bounds::NAMES;
use crate::cli::shared::ToolVerb;
use crate::cli::values::{FilePath, Lines};

flag! {
    /// A name no role row answers is refused naming the roles there are, and is not printed.
    pub BindRole: Value<Text> = "role", "The role to bind, over the key and the variable"
}

flag! {
    pub Format: Value<Lines> = "format",
    "How it is printed: `text`, a line each, or `json`, one array"
}

flag! {
    pub DeniedOnly: Switch = "denied",
    "The verbs taken off, with the denial of each, in place of the verbs offered"
}

flag! {
    pub Address: Switch = "address",
    "The entry's agent address, marked with the session's id, in place of the handle"
}

flag! {
    pub Against: Value<FilePath> = "against",
    "A settings file under the workspace root or the host's config directory to compare the seat's \
     user settings with"
}

flag! {
    pub KeyList: Value<FilePath> = "list",
    "The vendor's list of settings keys, read under the same roots, which names a path that differs \
     by the levels of its key where no level of the path holds a dot"
}

operand! { pub Names: Rest<Text, NAMES> = "name", "seats or roles, by id; none means every one" }
operand! { pub Class: One<Text> = "class", "the class to dispatch" }
operand! { pub Id: Optional<Text> = "id", "a seat's or a role's id; none means the bound seat" }

command! {
    /// The role is `[session] role`, read through the manifest's layers, the variable
    /// `[session] role_var` names over it where that is set, and `--role` over both. The seat is
    /// composed from the checked-out head only.
    pub Bind = "bind",
    "Bind the session to the seat its role gives, and write the binding record under the clone's \
     common git directory" {
        flags: [BindRole],
        operands: [],
        sub: [],
    }
}

command! {
    pub Check = "check",
    "Compose every seat and every role naming classes, or those named, and print one line a refusal \
     and exit 1; nothing, and exit 0, when all hold" {
        flags: [],
        operands: [Names],
        sub: [],
    }
}

command! {
    /// Answered from the binding record: exit 0 naming the seat it runs under, or exit 1 and one
    /// line.
    pub MayDispatch = "may-dispatch", "Whether the bound seat may dispatch a class" {
        flags: [],
        operands: [Class],
        sub: [],
    }
}

command! {
    /// One JSON object on standard input, from the denials of the bound seat: where a line with no
    /// parentheses refuses it, print the denial's id, its reason and its allowed form as one line on
    /// standard error and exit 2; where none does or no seat is bound, print nothing and exit 0. A
    /// line in parentheses is matched against no call.
    pub Denied = "denied", "Answer the call the host hands a hook" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    /// A line a verb, the row's id, its verb and its reach, from the tool rows the seat's classes
    /// give that no deny line of the seat matches. With no id the bound seat, answered from the
    /// binding record; with a seat's or a role's id, that seat composed from the checked-out head
    /// with nothing written. `--denied` prints the verbs its classes give that a deny line takes
    /// off, each with the id of the denial whose line matched. With no seat bound it says so on
    /// standard error and prints the listing of nothing.
    pub Offered = "offered", "Print the verbs a seat is offered" {
        flags: [Format, DeniedOnly],
        operands: [Id],
        sub: [],
    }
}

command! {
    /// Answered from the binding record as the bind resolved it and from nothing a session writes
    /// for itself. With `--address`, print the entry's agent address with the session's id the
    /// tree's start record holds as its mark after a plus; where the record holds none, print the
    /// address with no mark and say so on standard error. One line on standard error and exit 1
    /// where no seat is bound, the seat names no identity, a seat formed of a role's classes among
    /// them, or the binding record does not read.
    pub Identity = "identity",
    "Print the handle of the identity the bound seat works under, which is who a session posts as" {
        flags: [Address],
        operands: [],
        sub: [],
    }
}

command! {
    /// The bound seat from the binding record, or the seat or role named, composed from the
    /// checked-out head with nothing written. `--format json` prints the same lines as one array.
    /// With `--against`, compare instead: print each path at which the settings file differs from
    /// the user settings the seat would be given, with no value, and exit 1 on any.
    pub Given = "given", "Print what a seat is given, through the printer" {
        flags: [Format, Against, KeyList],
        operands: [Id],
        sub: [],
    }
}

command! {
    pub Seat = "seat",
    "The seat a session runs on: binding it at a start, checking that every seat's classes sum with \
     no clash left open, and which classes the bound seat may dispatch" {
        flags: [],
        operands: [ToolVerb],
        sub: [Bind, Check, MayDispatch, Denied, Offered, Identity, Given],
    }
}
