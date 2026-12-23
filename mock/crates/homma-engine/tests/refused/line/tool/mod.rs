//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What every fixture here declares: a tool whose commands have between them a flag and an operand of
//! each kind a line can give and of each it cannot. The line itself is the engine's own file, taken
//! in by its path, since a program has no library to name.

#![allow(dead_code, unused_imports, unfulfilled_lint_expectations)]

#[path = "../../../../src/cmd/more/line.rs"]
pub mod line;

pub use kolli::{
    Attached,
    Count,
    Handed,
    Needed,
    Number,
    One,
    Optional,
    Rest,
    Several,
    Switch,
    Text,
    Value,
    Values,
    command,
    flag,
    operand,
    set,
};
pub use line::{Line, Word};

flag! { pub Loud: Switch = "loud", "" }
flag! { pub Limit: Value<Number> = "limit", "" }
flag! { pub Brief: Needed<Text> = "brief", "" }
flag! { pub Kind: Attached<Text> = "kind", "" }
flag! { pub Many: Values<Text, 2> = "many", "" }
flag! { pub Louder: Count = "louder", "" }
flag! { pub Stray: Switch = "stray", "" }

operand! { pub From: One<Text> = "from", "" }
operand! { pub To: Optional<Text> = "to", "" }
operand! { pub Files: Several<Text, 2> = "file", "" }
operand! { pub Words: Rest<Text, 2> = "word", "" }
operand! { pub Verbatim: Handed = "verbatim", "" }

command! { pub Plain = "plain", "" { flags: [Loud, Limit], operands: [], sub: [] } }
command! { pub Owing = "owing", "" { flags: [Brief], operands: [], sub: [] } }
command! { pub Copy = "copy", "" { flags: [], operands: [From, To], sub: [] } }
command! { pub Read = "read", "" { flags: [], operands: [Files], sub: [] } }
command! { pub Say = "say", "" { flags: [Kind, Many], operands: [Words], sub: [] } }
command! { pub Counted = "counted", "" { flags: [Louder], operands: [], sub: [] } }
command! { pub Passed = "passed", "" { flags: [], operands: [Verbatim], sub: [] } }
command! { pub Leaf = "leaf", "" { flags: [], operands: [], sub: [] } }
command! { pub Group = "group", "" { flags: [], operands: [], sub: [Leaf] } }
command! { pub Tool = "tool", "" {
    flags: [Stray],
    operands: [],
    sub: [Plain, Owing, Copy, Read, Say, Counted, Passed, Group],
} }

/// What reads the lines of the tool.
pub struct Hand;

impl kolli::Handler for Hand {
    type Out = ();
    type Root = Tool;
}

impl line::Root for Tool {
    type ReadBy = Hand;
}

/// `text` as a word of plain text.
pub fn text(text: &str) -> Word<Text> {
    Word::read(text).unwrap()
}

/// `text` as a word of a count.
pub fn number(text: &str) -> Word<Number> {
    Word::read(text).unwrap()
}
