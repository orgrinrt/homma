//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------
//! The two shapes a row's marker counts in: the stopped shell command restated
//! with the marker after it, and a marker call, which runs the stopped call in
//! its place.

use homma_api::Nudge;
use regex::Regex;

/// The one tool whose call is a command, and can restate the stopped call.
pub(crate) const SHELL_TOOL: &str = "Bash";

/// A call carrying a row's marker in one of the two shapes it counts in.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Marked<'t> {
    /// `<call> # <marker> <why>`, the comment on a shell command's last line,
    /// after other text on it or alone on it: the call is everything before
    /// the `#`.
    Restated {
        call:   &'t str,
        reason: &'t str,
    },
    /// The marker line and nothing else: a shell command that is
    /// `: <marker> <why>`, or any other tool's input holding that line as one
    /// of its texts.
    Alone {
        reason: &'t str,
    },
}

/// What in a `: <marker> <why>` command would run something beside the `:`.
const RUNS_MORE: &[&str] = &["\n", ";", "&", "|", "<", ">", "`", "$("];

/// What the shell's marker call cannot hold in its reason, as a stop names it: each entry of
/// [`RUNS_MORE`] in backticks and the backtick by its name. The newline is left out, since a stop
/// says it as the reason being one line.
pub(crate) fn kept_out() -> String {
    let named: Vec<String> = RUNS_MORE
        .iter()
        .filter(|s| **s != "\n")
        .map(|s| if *s == "`" { "a backtick".to_string() } else { format!("`{s}`") })
        .collect();
    match named.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => named.concat(),
    }
}

/// The shape the row's marker takes in the call, or none where it is absent or
/// in any other shape. `text` is the shell's command; `input` the tool's input.
pub(crate) fn marked<'t>(
    row: &Nudge,
    tool: &str,
    text: &'t str,
    input: Option<&'t serde_json::Value>,
) -> Option<Marked<'t>> {
    let marker = row.answer()?;
    if tool != SHELL_TOOL {
        return input.and_then(|i| alone_in(marker, i)).map(|reason| {
            Marked::Alone {
                reason,
            }
        });
    }
    let text = text.trim();
    if !RUNS_MORE.iter().any(|s| text.contains(s)) {
        if let Some(reason) = line(marker, text) {
            return Some(Marked::Alone {
                reason,
            });
        }
    }
    let start = text.rfind('\n').map_or(0, |i| i + 1);
    let re = Regex::new(&format!(
        r"(?:\A|[ \t])#[ \t]*{}:?(?:[ \t][^\n]*)?\z",
        regex::escape(marker)
    ))
    .ok()?;
    let found = re.find(&text[start ..])?;
    let at = start + found.start();
    let reason = after(marker, text[at ..].trim_start().strip_prefix('#')?)?;
    let call = text[.. at].trim_end();
    (!call.is_empty()).then_some(Marked::Restated {
        call,
        reason,
    })
}

/// The reason of the first text in `input`, at any depth, that is the marker
/// line on one line and nothing else.
fn alone_in<'t>(marker: &str, input: &'t serde_json::Value) -> Option<&'t str> {
    match input {
        serde_json::Value::String(s) => {
            let s = s.trim();
            (!s.contains('\n')).then(|| line(marker, s)).flatten()
        },
        serde_json::Value::Array(a) => a.iter().find_map(|v| alone_in(marker, v)),
        serde_json::Value::Object(o) => o.values().find_map(|v| alone_in(marker, v)),
        _ => None,
    }
}

/// The reason in `text` when it is `: <marker> <why>`.
fn line<'t>(marker: &str, text: &'t str) -> Option<&'t str> {
    text.strip_prefix(':').and_then(|t| after(marker, t))
}

/// The reason in `text` when it is the marker as a word, a colon after it
/// taken as a space, and the reason after it.
fn after<'t>(marker: &str, text: &'t str) -> Option<&'t str> {
    let rest = text.trim_start().strip_prefix(marker)?;
    let rest = rest.strip_prefix(':').unwrap_or(rest);
    (rest.is_empty() || rest.starts_with([' ', '\t'])).then(|| rest.trim())
}

/// Whether two texts of a call are the same call, their leading and trailing
/// whitespace left out.
pub(crate) fn same(a: &str, b: &str) -> bool {
    a.trim() == b.trim()
}
