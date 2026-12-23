//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! `homma fetch`.

use kolli::{One, Rest, Switch, Text, command, flag, operand};

/// How many words a line hands on to the program that fetches.
const HANDED_ON: usize = 32;

flag! {
    pub Again: Switch = "again",
    "Fetch it from the web whatever the workspace holds"
}
operand! { pub Url: One<Text> = "url", "the address of the page" }
operand! {
    pub Words: Rest<Text, HANDED_ON> = "word",
    "what the program that fetches is given after the address; after `--` where it opens with a dash"
}

command! {
    /// The pages are the files under the `stores` of `[fetch]` in the manifest, each beside a record of
    /// its address. One that is held, or held under an address near it, is answered with its place, and nothing is
    /// asked of the web; nor is it where a record that may be of the address does not read. Where none is
    /// held, or with `--again`, the `command` of the table is started with the address, and the page it
    /// filed is the answer. An address is compared without its fragment.
    /// What of the workspace cites it stands after the pages, by the presets `beside` of the table names.
    pub Fetch = "fetch", "Where a page of the web is in the workspace, fetched and filed where it is not" {
        flags: [Again],
        operands: [Url, Words],
        sub: [],
    }
}
