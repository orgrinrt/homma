//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The one matcher of a permission line: a function of its inputs, the host's rule language as
//! the design reads it. A line with no parentheses names a tool, a wildcard there matching any
//! text and a server's name every tool of that server. A line on the shell tool is matched
//! against the text of one command of a shell call, its leading assignments and the wrappers it
//! lists taken off, a quoted word whole, `*` standing for any text with spaces among it, a rule
//! with no `*` matching one exact command, and a trailing ` *` that is the line's only wildcard
//! matching the bare command too. Splitting a call's text into its commands is not done here.

/// A wrapper of a command the matcher takes off: its word and the number of words it takes after
/// it, each a quoted word counted whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wrapper {
    word:  String,
    takes: usize,
}

impl Wrapper {
    /// The wrapper `word`, taking `takes` words after it.
    pub fn new(word: impl Into<String>, takes: usize) -> Self {
        Self {
            word: word.into(),
            takes,
        }
    }
}

/// A call of the host the matcher asks of a line: the name of its tool and, for a call of the
/// shell tool, the text of one command of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Call<'a> {
    tool:    &'a str,
    command: Option<&'a str>,
}

impl<'a> Call<'a> {
    /// A call of the tool `name` that holds no command.
    pub const fn tool(name: &'a str) -> Self {
        Self {
            tool:    name,
            command: None,
        }
    }

    /// A call of the shell tool `tool`, one command of it given as written.
    pub const fn shell(tool: &'a str, command: &'a str) -> Self {
        Self {
            tool,
            command: Some(command),
        }
    }
}

/// Whether the permission line `line` matches `call`, the command of a shell call with each of
/// `wrappers` taken off where it leads it. A line on a tool other than the call's, a line with
/// an argument over a call that holds no command, and a line whose parentheses do not close
/// match nothing.
pub fn line_matches(line: &str, call: &Call<'_>, wrappers: &[Wrapper]) -> bool {
    let Some(open) = line.find('(') else {
        return tool_matches(line, call.tool);
    };
    let (Some(spec), Some(command)) = (line[open + 1 ..].strip_suffix(')'), call.command) else {
        return false;
    };
    line[.. open] == *call.tool && spec_matches(spec, bare(command, wrappers))
}

/// Whether the line with no parentheses `line` names the tool `name`: by a glob, or, where it is
/// a server's name, as the prefix of every tool of that server.
fn tool_matches(line: &str, name: &str) -> bool {
    glob(line, name)
        || (line.starts_with("mcp__")
            && !line.contains('*')
            && name
                .strip_prefix(line)
                .is_some_and(|rest| rest.starts_with("__")))
}

/// Whether the argument `spec` of a line matches the command `text`: a glob over all of it, and
/// where the line's only wildcard is its trailing ` *` or `:*`, the bare command as well.
fn spec_matches(spec: &str, text: &str) -> bool {
    let lead = spec
        .strip_suffix(" *")
        .or_else(|| spec.strip_suffix(":*"))
        .filter(|lead| !lead.contains('*'));
    match lead {
        Some(lead) => {
            text == lead
                || text
                    .strip_prefix(lead)
                    .is_some_and(|rest| rest.starts_with(' '))
        },
        None => glob(spec, text),
    }
}

/// Whether `text` is all of what `pattern` spells, `*` standing for any text, none included.
fn glob(pattern: &str, text: &str) -> bool {
    let (p, t): (Vec<char>, Vec<char>) = (pattern.chars().collect(), text.chars().collect());
    let (mut pi, mut ti) = (0, 0);
    let mut resume: Option<(usize, usize)> = None;
    while ti < t.len() {
        if p.get(pi) == Some(&'*') {
            resume = Some((pi, ti));
            pi += 1;
        } else if p.get(pi) == t.get(ti) {
            pi += 1;
            ti += 1;
        } else if let Some((star, at)) = resume {
            resume = Some((star, at + 1));
            pi = star + 1;
            ti = at + 1;
        } else {
            return false;
        }
    }
    p[pi ..].iter().all(|c| *c == '*')
}

/// The byte range of each word of `text`, a word whole through a quote, single or double, and
/// through a backslash.
fn words(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let (mut start, mut quote, mut escaped) = (None, None, false);
    for (at, c) in text.char_indices() {
        if escaped {
            escaped = false;
        } else if c == '\\' && quote != Some('\'') {
            escaped = true;
            start.get_or_insert(at);
        } else if let Some(q) = quote {
            if c == q {
                quote = None;
            }
        } else if c == '\'' || c == '"' {
            quote = Some(c);
            start.get_or_insert(at);
        } else if c.is_whitespace() {
            if let Some(s) = start.take() {
                out.push(s .. at);
            }
        } else {
            start.get_or_insert(at);
        }
    }
    if let Some(s) = start {
        out.push(s .. text.len());
    }
    out
}

/// Whether the word is an assignment of the shell: a name, then `=`.
fn assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        name.chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// The command `text` with its leading assignments and the `wrappers` that lead it taken off,
/// each wrapper only where it has the words it takes after it, the rest of the text as written.
fn bare<'a>(text: &'a str, wrappers: &[Wrapper]) -> &'a str {
    let spans = words(text);
    let mut at = 0;
    while let Some(span) = spans.get(at) {
        let word = &text[span.clone()];
        if assignment(word) {
            at += 1;
        } else if let Some(w) = wrappers
            .iter()
            .find(|w| w.word == word && at + w.takes < spans.len())
        {
            at += 1 + w.takes;
        } else {
            break;
        }
    }
    spans.get(at).map_or("", |s| text[s.start ..].trim_end())
}
