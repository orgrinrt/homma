//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What every fixture here declares: a tool with a command that has a flag and an operand of each
//! kind a line can give, and one with no operand. The line itself is the engine's own file, taken in
//! by its path, since a program has no library to name.

#![allow(dead_code, unused_imports, unfulfilled_lint_expectations)]

#[path = "../../../../src/cmd/more/line.rs"]
pub mod line;

pub use kolli::{
    Needed,
    Number,
    One,
    Optional,
    Several,
    Switch,
    Text,
    Value,
    command,
    flag,
    operand,
    set,
};
pub use line::{Line, Word};

flag! { pub Loud: Switch = "loud", "" }
flag! { pub Limit: Value<Number> = "limit", "" }
flag! { pub Brief: Needed<Text> = "brief", "" }
flag! { pub Stray: Switch = "stray", "" }

operand! { pub From: One<Text> = "from", "" }
operand! { pub To: Optional<Text> = "to", "" }
operand! { pub Files: Several<Text, 2> = "file", "" }

command! { pub Plain = "plain", "" { flags: [Loud, Limit], operands: [], sub: [] } }
command! { pub Owing = "owing", "" { flags: [Brief], operands: [], sub: [] } }
command! { pub Copy = "copy", "" { flags: [], operands: [From, To], sub: [] } }
command! { pub Read = "read", "" { flags: [], operands: [Files], sub: [] } }
command! { pub Tool = "tool", "" { flags: [Stray], operands: [], sub: [Plain, Owing, Copy, Read] } }

/// `text` as a word of plain text.
pub fn text(text: &str) -> Word<Text> {
    Word::read(text).unwrap()
}

/// `text` as a word of a count.
pub fn number(text: &str) -> Word<Number> {
    Word::read(text).unwrap()
}
