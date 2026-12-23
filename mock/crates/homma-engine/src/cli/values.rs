//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The values the command line reads that are not plain text, each refused in its own words.

use std::cell::RefCell;
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use homma_core::change;
use kolli::{FromArg, Outcome};

use crate::cmd::status::only::Population;

/// Output format for command results.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    /// Plain text, designed for terminal readers.
    Human,
    /// One JSON document per command, suitable for piping into `jq`.
    Json,
}

/// How the printer's lines are printed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineFormat {
    /// One line of text each.
    Text,
    /// One JSON array of the lines.
    Json,
}

/// The roles, at the command line.
///
/// A separate enum from the registry's own so that the command surface can name
/// them without the vocabulary crate depending on the argument reader.
#[derive(Debug, Clone, Copy)]
pub enum RoleArg {
    King,
    Hand,
    Expert,
    General,
    Journeyman,
}

impl From<RoleArg> for homma_api::Role {
    fn from(r: RoleArg) -> Self {
        match r {
            RoleArg::King => homma_api::Role::King,
            RoleArg::Hand => homma_api::Role::Hand,
            RoleArg::Expert => homma_api::Role::Expert,
            RoleArg::General => homma_api::Role::General,
            RoleArg::Journeyman => homma_api::Role::Journeyman,
        }
    }
}

/// Why a text is no value of a type that says so in fixed words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotOne(&'static str);

impl fmt::Display for NotOne {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// The form of a question asked of the files under a directory.
#[cfg(feature = "search")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// An expression each line is matched with.
    Pattern,
    /// A glob each file's path is matched with.
    Glob,
    /// Words the lines nearest to are looked for.
    Prose,
}

#[cfg(feature = "search")]
impl Form {
    /// The word `--form` takes for it.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Pattern => "pattern",
            Self::Glob => "glob",
            Self::Prose => "prose",
        }
    }
}

/// A value type over a closed set of words.
macro_rules! words {
    ($(#[$meta:meta])* $name:ident : $value:ty = $shown:literal, $refused:literal, {
        $($word:literal => $of:expr),+ $(,)?
    }) => {
        $(#[$meta])*
        #[derive(Debug)]
        pub struct $name;

        impl FromArg for $name {
            type Err = NotOne;
            type Value<'a> = $value;

            const NAME: &'static str = $shown;

            fn from_arg(text: &str) -> Outcome<$value, NotOne> {
                match text {
                    $($word => Outcome::Ok($of),)+
                    _ => Outcome::Err(NotOne($refused)),
                }
            }
        }
    };
}

words! {
    /// How a command's result is printed.
    Format: OutputFormat = "format", "it is `human` or `json`", {
        "human" => OutputFormat::Human,
        "json" => OutputFormat::Json,
    }
}

words! {
    /// How a printer's lines are printed.
    Lines: LineFormat = "format", "it is `text` or `json`", {
        "text" => LineFormat::Text,
        "json" => LineFormat::Json,
    }
}

#[cfg(feature = "search")]
words! {
    /// The form of a question asked of files.
    FormWord: Form = "form", "it is `pattern`, `glob` or `prose`", {
        "pattern" => Form::Pattern,
        "glob" => Form::Glob,
        "prose" => Form::Prose,
    }
}

words! {
    /// The role of an identity of the registry.
    Kin: RoleArg = "role", "it is `king`, `hand`, `expert`, `general` or `journeyman`", {
        "king" => RoleArg::King,
        "hand" => RoleArg::Hand,
        "expert" => RoleArg::Expert,
        "general" => RoleArg::General,
        "journeyman" => RoleArg::Journeyman,
    }
}

words! {
    /// A population of a status, by its key in the document.
    PopulationName: Population = "population",
    "it is `forges`, `repos`, `injected`, `agent`, `configs`, `worktrees` or `stray_targets`", {
        "forges" => Population::Forges,
        "repos" => Population::Repos,
        "injected" => Population::Injected,
        "agent" => Population::Agent,
        "configs" => Population::Configs,
        "worktrees" => Population::Worktrees,
        "stray_targets" => Population::StrayTargets,
    }
}

/// A value type that reads the text by the type's own `FromStr`, and refuses in its error's words.
macro_rules! parsed {
    ($(#[$meta:meta])* $name:ident : $value:ty = $shown:literal) => {
        $(#[$meta])*
        #[derive(Debug)]
        pub struct $name;

        impl FromArg for $name {
            type Err = <$value as FromStr>::Err;
            type Value<'a> = $value;

            const NAME: &'static str = $shown;

            fn from_arg(text: &str) -> Outcome<$value, Self::Err> {
                match text.parse() {
                    Ok(value) => Outcome::Ok(value),
                    Err(why) => Outcome::Err(why),
                }
            }
        }
    };
}

parsed!(
    /// A release level.
    LevelName: homma_api::Level = "level"
);
parsed!(
    /// A release version.
    VersionNumber: homma_api::Version = "version"
);
parsed!(
    /// A role row's id.
    RoleId: homma_api::session::RoleName = "role"
);
parsed!(
    /// Where a session runs.
    PlaceName: homma_api::session::Place = "place"
);
parsed!(
    /// An instant, RFC 3339.
    Instant: jiff::Timestamp = "instant"
);
parsed!(
    /// A number of minutes.
    Minutes: u32 = "n"
);
parsed!(
    /// A number that counts places or characters.
    Size: usize = "n"
);
parsed!(
    /// The number a rest is kept under.
    KeptNumber: u64 = "n"
);
parsed!(
    /// A number of seconds.
    Seconds: u32 = "seconds"
);
parsed!(
    /// An open file descriptor's number.
    Descriptor: i32 = "fd"
);

/// A count of at least one.
#[derive(Debug)]
pub struct AtLeastOne;

impl FromArg for AtLeastOne {
    type Err = NotOne;
    type Value<'a> = u32;

    const NAME: &'static str = "count";

    fn from_arg(text: &str) -> Outcome<u32, NotOne> {
        match text.parse::<u32>() {
            Ok(n) if n > 0 => Outcome::Ok(n),
            _ => Outcome::Err(NotOne("a count is a whole number of at least one")),
        }
    }
}

/// Lines of a file, counted from one: `<a>-<b>`, `<a>-` to the end, or `<a>` alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinesOf {
    pub first: usize,
    /// The last of them, none to the end of the file.
    pub last:  Option<usize>,
}

/// A range of lines, which opens at one or later and never ends before it opens.
#[derive(Debug)]
pub struct LineRange;

impl FromArg for LineRange {
    type Err = NotOne;
    type Value<'a> = LinesOf;

    const NAME: &'static str = "a-b";

    fn from_arg(text: &str) -> Outcome<LinesOf, NotOne> {
        const FORM: &str = "lines are `<a>-<b>`, `<a>-` or `<a>`, whole numbers from one";
        let number = |text: &str| {
            let digits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
            text.parse::<usize>().ok().filter(|n| digits && *n > 0)
        };
        let (first, last) = match text.split_once('-') {
            None => (number(text), number(text).map(Some)),
            Some((first, "")) => (number(first), Some(None)),
            Some((first, last)) => (number(first), number(last).map(Some)),
        };
        match (first, last) {
            (Some(first), Some(Some(last))) if last < first => {
                Outcome::Err(NotOne("the range ends before it starts"))
            },
            (Some(first), Some(last)) => {
                Outcome::Ok(LinesOf {
                    first,
                    last,
                })
            },
            _ => Outcome::Err(NotOne(FORM)),
        }
    }
}

/// A path, which is never empty.
#[derive(Debug)]
pub struct FilePath;

impl FromArg for FilePath {
    type Err = NotOne;
    type Value<'a> = &'a str;

    const NAME: &'static str = "path";

    fn from_arg(text: &str) -> Outcome<&str, NotOne> {
        if text.is_empty() {
            return Outcome::Err(NotOne("a path is never empty"));
        }
        Outcome::Ok(text)
    }
}

/// A process as the system numbers it.
#[cfg(unix)]
pub type ProcessId = rustix::process::Pid;
/// A process as the system numbers it: there are no such numbers to wait on here.
#[cfg(not(unix))]
pub type ProcessId = std::convert::Infallible;

/// The number of a process, never a name.
#[derive(Debug)]
pub struct ProcessNumber;

impl FromArg for ProcessNumber {
    type Err = NotOne;
    type Value<'a> = ProcessId;

    const NAME: &'static str = "n";

    #[cfg(unix)]
    fn from_arg(text: &str) -> Outcome<ProcessId, NotOne> {
        let number = text.parse().ok().filter(|number| *number > 0);
        match number.and_then(ProcessId::from_raw) {
            Some(pid) => Outcome::Ok(pid),
            None => {
                Outcome::Err(NotOne(
                    "no process has such a number, and one is waited on by its number, never by a name",
                ))
            },
        }
    }

    #[cfg(not(unix))]
    fn from_arg(_: &str) -> Outcome<ProcessId, NotOne> {
        Outcome::Err(NotOne("there are no process numbers to wait on here"))
    }
}

/// A text, which is never empty.
#[derive(Debug)]
pub struct SomeText;

impl FromArg for SomeText {
    type Err = NotOne;
    type Value<'a> = &'a str;

    const NAME: &'static str = "text";

    fn from_arg(text: &str) -> Outcome<&str, NotOne> {
        if text.is_empty() {
            return Outcome::Err(NotOne("the text is never empty"));
        }
        Outcome::Ok(text)
    }
}

/// One revision, which is never an option of git's.
#[derive(Debug)]
pub struct Revision;

impl FromArg for Revision {
    type Err = NotOne;
    type Value<'a> = &'a str;

    const NAME: &'static str = "rev";

    fn from_arg(text: &str) -> Outcome<&str, NotOne> {
        if change::is_revision(text) {
            Outcome::Ok(text)
        } else {
            Outcome::Err(NotOne("it is no name of one commit"))
        }
    }
}

/// The two ends of a change, or one that the working tree is held against.
#[derive(Debug)]
pub struct Between;

impl FromArg for Between {
    type Err = NotOne;
    type Value<'a> = change::Range<'a>;

    const NAME: &'static str = "range";

    fn from_arg(text: &str) -> Outcome<change::Range<'_>, NotOne> {
        match change::Range::of(text) {
            Some(range) => Outcome::Ok(range),
            None => Outcome::Err(NotOne("a range is `a..b`, `a...b` or one revision")),
        }
    }
}

/// Where a hunk begins: a path from the top of the tree, and a line of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place<'a> {
    pub path: &'a str,
    pub line: u64,
}

impl fmt::Display for Place<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.path, self.line)
    }
}

impl FromArg for Place<'static> {
    type Err = NotOne;
    type Value<'a> = Place<'a>;

    const NAME: &'static str = "path:line";

    fn from_arg(text: &str) -> Outcome<Place<'_>, NotOne> {
        // the last colon, since a path may hold one
        let place = text
            .rsplit_once(':')
            .filter(|(path, _)| !path.is_empty())
            .and_then(|(path, line)| Some((path, line.parse().ok()?)));
        match place {
            Some((path, line)) => {
                Outcome::Ok(Place {
                    path,
                    line,
                })
            },
            None => Outcome::Err(NotOne("a place is `<path>:<line>`")),
        }
    }
}

/// What a call was shown, in eight characters, which the call that acts on it gives back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mark(u32);

impl Mark {
    /// The mark of a digest.
    pub const fn of(digest: &[u8; 32]) -> Self {
        Self(u32::from_be_bytes([
            digest[0], digest[1], digest[2], digest[3],
        ]))
    }
}

impl fmt::Display for Mark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:08x}", self.0)
    }
}

impl FromArg for Mark {
    type Err = NotOne;
    type Value<'a> = Self;

    const NAME: &'static str = "mark";

    fn from_arg(text: &str) -> Outcome<Self, NotOne> {
        match u32::from_str_radix(text, 16) {
            // one spelling a mark, so a sign, an upper case or a missing zero is none
            Ok(mark) if Self(mark).to_string() == text => Outcome::Ok(Self(mark)),
            _ => Outcome::Err(NotOne("a mark is the eight characters a call was given")),
        }
    }
}

/// The manifest and the directory the root's flags named.
#[derive(Debug, Default, Clone)]
struct Named {
    config: Option<PathBuf>,
    dir:    Option<PathBuf>,
}

thread_local! {
    static NAMED: RefCell<Named> = RefCell::default();
}

/// The manifest and the directory the root's flags of the line read on this thread named.
///
/// A stop for help hands no flag back, and the root's screen lists the tools of the workspace the
/// line names, so the two value types below note what the reader bound. The frame of an answer asks it
/// too, for the lines it prints. It is what was read last: a `Word` of either type notes its text as
/// well.
pub fn named() -> (Option<PathBuf>, Option<PathBuf>) {
    NAMED.with_borrow(|named| (named.config.clone(), named.dir.clone()))
}

/// A [`FilePath`] that notes what it bound.
macro_rules! noted {
    ($(#[$meta:meta])* $name:ident => $field:ident) => {
        $(#[$meta])*
        #[derive(Debug)]
        pub struct $name;

        impl FromArg for $name {
            type Err = NotOne;
            type Value<'a> = &'a str;

            const NAME: &'static str = FilePath::NAME;

            fn from_arg(text: &str) -> Outcome<&str, NotOne> {
                let bound = FilePath::from_arg(text);
                if let Outcome::Ok(path) = bound {
                    NAMED.with_borrow_mut(|named| named.$field = Some(PathBuf::from(path)));
                }
                bound
            }
        }
    };
}

noted!(
    /// The manifest `--config` names.
    ManifestFile => config
);
noted!(
    /// The directory `--dir` names.
    WorkspaceDir => dir
);

#[cfg(test)]
mod tests {
    use super::*;

    // Mutation that fails it: a line zero, a sign or a gap read as a number, or a range read backwards.
    #[test]
    fn a_range_of_lines_is_read_in_its_three_forms_and_refused_in_any_other() {
        let read = |text| {
            match LineRange::from_arg(text) {
                Outcome::Ok(lines) => Ok((lines.first, lines.last)),
                Outcome::Err(why) => Err(why.0),
            }
        };
        assert_eq!(read("3"), Ok((3, Some(3))));
        assert_eq!(read("3-"), Ok((3, None)));
        assert_eq!(read("3-3"), Ok((3, Some(3))));
        assert_eq!(read("3-12"), Ok((3, Some(12))));
        assert_eq!(read("9-3"), Err("the range ends before it starts"));
        for refused in ["", "-", "-3", "0", "0-3", "+3", "3-+4", "3 -4", "3-4-5", "a", "3:4"] {
            assert!(read(refused).is_err(), "{refused}");
        }
    }
}
