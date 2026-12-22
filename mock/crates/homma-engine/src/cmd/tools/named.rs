//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The commands a code span names, for both questions of `homma tools uncovered`.

use homma_api::Wrapper;
use homma_org::seats::Commands;

/// The commands of `span`, read as a shell call is with `wrappers` off each, wherever in it one
/// stands. A span is written for a person, so one that does not read as a call, for a `<name>` in it
/// above all, is one command whole, its text trimmed.
pub(super) fn commands(span: &str, wrappers: &[Wrapper]) -> Vec<String> {
    Commands::read(span, wrappers).map_or_else(
        |_| vec![span.trim().to_string()],
        |read| read.iter().map(|c| c.text().to_string()).collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::commands;

    // Mutation that fails it: a span that does not read named by nothing, or read in part.
    #[test]
    fn a_span_that_does_not_read_as_a_call_is_one_command_whole() {
        assert_eq!(commands(" homma a <name> ", &[]), ["homma a <name>"]);
        assert_eq!(commands("homma a \"b", &[]), ["homma a \"b"]);
        assert_eq!(commands("  ", &[]), Vec::<String>::new());
    }

    // Mutation that fails it: the span taken whole where it reads, or a nested command left out.
    #[test]
    fn a_span_that_reads_is_each_of_its_commands_nested_ones_among_them() {
        assert_eq!(commands("cd x && homma a", &[]), ["cd x", "homma a"]);
        assert_eq!(commands("a $(homma b) | c", &[]), [
            "a $(homma b)",
            "homma b",
            "c"
        ]);
        assert_eq!(commands("if homma a; then b; fi", &[]), ["homma a", "b"]);
    }
}
