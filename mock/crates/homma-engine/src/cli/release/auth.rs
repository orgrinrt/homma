//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma release auth`.

use kolli::{One, Switch, Text, command, flag, operand};

flag! {
    alone pub NoBrowser: Switch = "no-browser", "Print a page's url rather than opening it"
}

flag! {
    /// The same of the one verb that opens a page, a mint page or the login page of a tool.
    pub FixNoBrowser: Switch = "no-browser", "Print a page's url rather than opening it"
}

operand! { pub Registry: One<Text> = "name", "the registry" }
operand! { pub Date: One<Text> = "date", "`YYYY-MM-DD` or `none`" }

command! {
    pub Status = "status", "Check only: no prompt, no browser; non-zero where anything is off" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    pub Fix = "fix", "Walk one through again, even where it passes" {
        flags: [FixNoBrowser],
        operands: [Registry],
        sub: [],
    }
}

command! {
    pub Forget = "forget", "Drop a stored token" {
        flags: [],
        operands: [Registry],
        sub: [],
    }
}

command! {
    pub Expiry = "expiry", "Correct a recorded expiry, `YYYY-MM-DD` or `none`, keeping the token" {
        flags: [],
        operands: [Registry, Date],
        sub: [],
    }
}

command! {
    pub Token = "token", "Print one token, for a publish to read" {
        flags: [],
        operands: [Registry],
        sub: [],
    }
}

command! {
    pub Npmrc = "npmrc", "Write the npmrc npm reads the token from, and print its path" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    pub Env = "env", "The export lines a publish script wants" {
        flags: [],
        operands: [],
        sub: [],
    }
}

command! {
    pub Diagnose = "diagnose", "What the store holds and what the registry answered" {
        flags: [],
        operands: [Registry],
        sub: [],
    }
}

command! {
    pub Auth = "auth",
    "The publish credentials, each proven live: with no verb, check all and walk through what needs \
     it, leaving the fine ones alone" {
        flags: [NoBrowser],
        operands: [],
        sub: [Status, Fix, Forget, Expiry, Token, Npmrc, Env, Diagnose],
    }
}
