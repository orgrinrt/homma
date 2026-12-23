//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The commands of a shell call: its text read through kolli's reader of one, each command given as
//! the text a permission line is matched against. The one place homma reads shell text. A text that
//! does not read whole gives nothing, so no command is ever missing without a word.

use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};

use homma_api::Wrapper;
use kolli::Outcome;
use kolli::call::{Found, Place, Refused, Simple, read};
use serde::Serialize;

/// How many commands the first reading of a call has room for.
const COMMANDS: usize = 16;

/// How many words, assignments among them, the first reading of a call has room for.
const WORDS: usize = 128;

/// The places the host's documentation does not say a line reaches into.
const UNSPOKEN: [Place; 4] = [Place::Condition, Place::Document, Place::Function, Place::Group];

/// One command of a shell call, as a permission line is matched against it: its words as written
/// with one space between two, its assignments, its redirections and the wrappers before it left
/// out. Only [`Commands::read`] makes one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Command {
    text:   String,
    spoken: bool,
}

impl Command {
    /// The text a line is matched against.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether the host's documentation says a line reaches where the command stands: after a
    /// separator, in a subshell, in a substitution or in a body, and at no depth in a condition, a
    /// here-document's body, a function's body or a group in braces.
    pub const fn spoken(&self) -> bool {
        self.spoken
    }

    /// The command `simple` is once `wrappers` are off it, none where no word is left.
    fn of(simple: &Simple<'_, '_>, wrappers: &[Wrapper]) -> Option<Self> {
        let words = unwrapped(simple.words, wrappers);
        (!words.is_empty()).then(|| {
            Self {
                text:   words.join(" "),
                spoken: !UNSPOKEN
                    .into_iter()
                    .any(|place| simple.within.hold(place).get()),
            }
        })
    }
}

/// `words` with each wrapper at its front taken off with the words it takes, for as long as one
/// stands there. A wrapper given an option stays on: what an option takes is not known.
fn unwrapped<'w, 't>(mut words: &'w [&'t str], wrappers: &[Wrapper]) -> &'w [&'t str] {
    while let Some((first, rest)) = words.split_first() {
        let Some(wrapper) = wrappers.iter().find(|w| w.word() == *first) else {
            break;
        };
        // The words it takes and the one it runs: an option among them is the wrapper's own.
        let own = wrapper.takes().saturating_add(1);
        if rest.iter().take(own).any(|w| w.starts_with('-')) {
            break;
        }
        words = rest.get(wrapper.takes() ..).unwrap_or_default();
    }
    words
}

/// A shell call's text that was not read into its commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unread;

impl fmt::Display for Unread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the text of the shell call does not read into its commands")
    }
}

impl std::error::Error for Unread {}

/// Every command of a shell call, in the order they are written, a command before the ones nested
/// in it. It is made by its read alone, so holding one is holding the whole call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commands(Vec<Command>);

impl Commands {
    /// The commands of `text`, each with `wrappers` taken off its front.
    ///
    /// # Errors
    /// The text does not read whole, or its reading panicked: the parser under it is not known to
    /// be free of panics, and one is a refusal as any other.
    pub fn read(text: &str, wrappers: &[Wrapper]) -> Result<Self, Unread> {
        caught(|| read_whole(text, wrappers)).map(Self)
    }

    /// Each command.
    pub fn iter(&self) -> std::slice::Iter<'_, Command> {
        self.0.iter()
    }
}

impl<'c> IntoIterator for &'c Commands {
    type IntoIter = std::slice::Iter<'c, Command>;
    type Item = &'c Command;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// What `reading` gives, a panic of it taken for nothing read. Nothing it borrows is looked at after
/// a panic, so no half-written state is seen.
fn caught<T>(reading: impl FnOnce() -> Option<T>) -> Result<T, Unread> {
    catch_unwind(AssertUnwindSafe(reading))
        .ok()
        .flatten()
        .ok_or(Unread)
}

/// The commands of `text`, none where kolli refuses it. A call too long for the first rows says how
/// many it needs of both, so the second reading has room for it.
fn read_whole(text: &str, wrappers: &[Wrapper]) -> Option<Vec<Command>> {
    let mut copy = vec![0_u8; text.len()];
    let (mut room, mut word_room) = (COMMANDS, WORDS);
    for _ in 0 .. 2 {
        let mut found = vec![Found::EMPTY; room];
        let mut words = vec![""; word_room];
        match read(
            text,
            found.as_mut_slice(),
            words.as_mut_slice(),
            copy.as_mut_slice(),
        ) {
            Outcome::Ok(call) => {
                return Some(
                    call.commands()
                        .filter_map(|simple| Command::of(&simple, wrappers))
                        .collect(),
                );
            },
            Outcome::Err(Refused::Exhausted {
                commands,
                words,
            }) => {
                room = room.max(commands.wanted);
                word_room = word_room.max(words.wanted);
            },
            Outcome::Err(_) => return None,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mutation that fails it: the reading called with no catch, which ends the test's thread on the
    // first line, or a panic answered as a call that holds no command.
    #[test]
    fn a_reading_that_panics_is_a_refusal() {
        assert_eq!(caught::<()>(|| panic!("a parser's own")), Err(Unread));
        assert_eq!(caught::<()>(|| None), Err(Unread));
        assert_eq!(caught(|| Some(1)), Ok(1));
    }
}
