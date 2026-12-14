//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The verbs a seat is offered, one meaning: a verb is offered where a tool row the seat's classes
//! give names it and no deny line of the seat matches the verb's command. The deny line is matched
//! through the one matcher, against the command's text whole, as the host matches a line on its shell
//! tool. A line broader than the verb's own, one of leading words or one kept as written, takes the
//! verb off, as the host would refuse its call; a guarded list's allow line makes no verb offered.

use std::collections::BTreeSet;

use super::calls::denial_lines;
use super::matching::{Call, line_matches};
use super::rows::{Rows, ToolRow};

/// What a seat's tool rows come to: the verbs it is offered, and the verbs its classes give that a
/// deny line takes off, each with the id of the denial whose line matched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offered<'r> {
    /// The tool rows offered, in the order of their ids.
    pub offered: Vec<&'r ToolRow>,
    /// The tool rows taken off, in the order of their ids, each with the denial that took it.
    pub taken:   Vec<(&'r ToolRow, &'r str)>,
}

impl Rows {
    /// The verbs of the tool rows `tools`, ids of the rows the seat's classes give, offered under
    /// the denials `denials`, ids of the rows its classes give: a line of a denial takes a verb off
    /// where `denied` says the seat's calls deny it and it matches the verb's command as a call of
    /// the shell tool `shell`. Of two denials that take a verb off, the first by id is named.
    pub fn offered<'r>(
        &'r self,
        tools: &BTreeSet<&str>,
        denials: &BTreeSet<&str>,
        shell: &str,
        denied: impl Fn(&str) -> bool,
    ) -> Offered<'r> {
        let mut offered = Vec::new();
        let mut taken = Vec::new();
        for tool in self
            .tools
            .values()
            .filter(|t| tools.contains(t.id.as_str()))
        {
            let command = tool.command();
            let call = Call::shell(shell, &command);
            let by = self
                .denials
                .values()
                .filter(|d| denials.contains(d.id.as_str()))
                .find(|d| {
                    denial_lines(Some(shell), d)
                        .iter()
                        .any(|line| denied(line) && line_matches(line, &call))
                });
            match by {
                Some(d) => taken.push((tool, d.id.as_str())),
                None => offered.push(tool),
            }
        }
        Offered {
            offered,
            taken,
        }
    }
}
