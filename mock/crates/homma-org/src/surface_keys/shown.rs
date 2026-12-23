//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! The printer's line type. Every output of a surface verb and of `homma
//! seat` is a run of these, so what a line can hold is what its builders take:
//! a key's levels, a row's place, a row's id, a number, a flag, a count, the
//! fixed words, and the fixed sentences of homma's own source. None takes a
//! text value or an item of a row's list. Three more are for `changes`
//! alone, whose list is carried into a commit message: a line of a guarded
//! list, a user hook registration and the words of the blessing, each built
//! only by the read of its committed source. Three more are for `seat denied`
//! alone: a denial's reason and the form allowed in its place, each given
//! only by the rows a read of the denial rows gave, and the command of the call
//! it refuses, given only by the read of the call.

use std::fmt;

mod said_seat;

use homma_api::surface_keys::{Form, KeyPlace};
use serde::Serialize;

use super::committed::{Blessing, HookEvent, ListLine, UserRegistration};
use super::denied_text::{AllowedForm, DenialReason};
use super::names::{KeyLevels, RowId, RowPlace};
use super::value::SurfaceValue;
use crate::seats::Command;

/// The fixed words a line may carry in place of a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Word {
    /// A value of text, never shown.
    Text,
    /// A list of items, never shown.
    Items,
    /// A secret, never held.
    Secret,
    /// A key taken out of every place.
    Absent,
    /// A value handed in by the program that works it out.
    Produced,
    /// A place holding another value than its row.
    Differs,
    /// A place lacking its row's key.
    Missing,
    /// A key homma set that no row gives any more.
    Stale,
    /// A key a settings file holds that the seat is not given.
    Extra,
}

impl Word {
    /// The word as printed.
    pub const fn as_str(self) -> &'static str {
        match self {
            Word::Text => "text",
            Word::Items => "items",
            Word::Secret => "secret",
            Word::Absent => "absent",
            Word::Produced => "produced",
            Word::Differs => "differs",
            Word::Missing => "missing",
            Word::Stale => "stale",
            Word::Extra => "extra",
        }
    }
}

/// A fixed sentence of homma's own a line may carry. The set is closed: each
/// is a constant here or, for the lines of `homma seat`, in this module's
/// child, and none is made from a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct Said(&'static str);

impl Said {
    /// A row the later commit holds and the earlier does not.
    pub const ADDED: Self = Self("added");
    /// Ahead of a place a row lies in.
    pub const AT: Self = Self("at");
    /// The key of the words a commit changing a row ends on.
    pub const BLESSING_KEY: Self = Self("[surface] blessing");
    /// Ahead of the level under which every setting is refused.
    pub const EVERY_SETTING_UNDER: Self = Self("every setting under");
    /// A row with no value of its own.
    pub const GIVEN_BY_CLASSES: Self = Self("given by classes");
    /// Why a guarded key is no surface row's.
    pub const GUARDED_IS_WRITTEN_ELSEWHERE: Self = Self(
        "an allow line for a verb or a change blessed by hand writes there, a surface row does not",
    );
    /// `changes` with no range where the head does not resolve and is not
    /// unborn.
    pub const HEAD_DOES_NOT_RESOLVE: Self = Self(
        "the head `HEAD` does not resolve and is not unborn, so no side of the change is read",
    );
    /// The home's user settings were last written for another seat.
    pub const HOME_IS_ANOTHER_SEAT_S: Self = Self(
        "the home's user settings are now another seat's, written from another clone, and a new \
         start here takes them back",
    );
    /// Ahead of the host version homma's guarded list was taken at, where the
    /// host a start hands in is newer.
    pub const HOST_IS_NEWER: Self = Self("the host is newer than homma's guarded list, which was");
    /// Where the host a start hands in is newer than the version the vendor's list
    /// file names it was taken at, so a key the host gained since is in no list.
    pub const HOST_IS_NEWER_THAN_THE_LIST_FILE: Self = Self(
        "the host is newer than the list file, which names the host version it was taken at on \
         its first line",
    );
    /// The host version `--host` hands in has a part that is no number.
    pub const HOST_VERSION_IS_NO_VERSION: Self =
        Self("the host version given is no version, a number at each of its dots");
    /// Ahead of the place a stop names.
    pub const IN: Self = Self("in");
    /// A key a row names, found in the shared project settings.
    pub const IN_THE_SHARED_SETTINGS: Self = Self("is found in the shared project settings");
    /// After the level under which every setting is refused.
    pub const IS_REFUSED_FOR_A_VARIABLE_S_ROW: Self =
        Self("is refused, since a variable is a row of its own form");
    /// A list of items that changed, none of them shown.
    pub const ITEMS_CHANGED: Self = Self("items changed");
    /// Ahead of the guarded entry a refused key lies under.
    pub const IT_LIES_UNDER: Self = Self("it lies under");
    /// After a class's id, ahead of a removal it needs left undone.
    pub const KEEPS: Self = Self("keeps");
    /// Ahead of a removal row's old and new limit.
    pub const LIMIT: Self = Self("limit");
    /// After the count of the guarded list keys read back from the binding
    /// record that lie under no setting entry: none of them is named, since
    /// that read builds no key's levels.
    pub const LIST_KEYS_OF_THE_RECORD_UNDER_NO_ENTRY: Self = Self(
        "of the binding record's guarded list keys lie under no setting entry of the guard, so \
         nothing is written: a new start writes the record again",
    );
    /// A commit changing a row whose message lacks the list or the blessing.
    pub const MESSAGE_LACKS_THE_LIST: Self = Self(
        "the commit changes the rows listed, and its message does not carry each line of the list \
         and end on the words of the blessing",
    );
    /// A row whose miss is reported.
    pub const MISS_REPORT: Self = Self("miss report");
    /// Ahead of a row's old and new miss rule.
    pub const MISS_RULE: Self = Self("miss rule");
    /// A row whose miss stops a start, ahead of the place to set it in.
    pub const MISS_STOP: Self = Self("miss stop");
    /// A place no session reads, so the check passes over it.
    pub const NOT_CHECKED: Self = Self("is not checked, since no session reads it");
    /// A row whose key the vendor's list does not hold.
    pub const NOT_IN_THE_LIST: Self = Self("is not in the list");
    /// `put` asked of a row that is not produced.
    pub const NOT_PRODUCED: Self =
        Self("is not a produced row, and only a produced row's value is put");
    /// A place no probe saw a session read the key in.
    pub const NOT_SEEN_READ: Self = Self("not seen read");
    /// After a role's id: the later commit's row of it names another seat.
    pub const NOW_NAMES_ANOTHER_SEAT: Self = Self("now names another seat");
    /// After a role's id: the later commit's row of it names other classes.
    pub const NOW_NAMES_OTHER_CLASSES: Self = Self("now names other classes");
    /// A commit changing a row where no blessing is configured.
    pub const NO_BLESSING: Self = Self(
        "the commit changes the rows listed, and no blessing is configured, so every such commit \
         is refused until it is",
    );
    /// A row with no miss rule.
    pub const NO_MISS_RULE: Self = Self("no miss rule");
    /// No row has the id asked for.
    pub const NO_ROW_OF_THAT_ID: Self = Self("no surface row has that id");
    /// `put` of an id no key row the binding record holds has.
    pub const NO_ROW_THE_START_READ: Self = Self(
        "no surface row the start read has that id, so nothing is written: a new start reads \
         the rows again",
    );
    /// `write` or `put` for a session no start bound: nothing is read or
    /// written.
    pub const NO_SEAT_IS_BOUND_SO_NOTHING_IS_WRITTEN: Self =
        Self("no seat is bound, so nothing is written: a start binds one with `homma seat bind`");
    /// `put` handed a value of no type the row's form takes.
    pub const NO_VALUE_OF_ITS_TYPE: Self =
        Self("is given no value of a type its form takes, so nothing is written");
    /// A removal row whose paths changed, none of them shown.
    pub const PATHS_CHANGED: Self = Self("paths changed");
    /// Ahead of a row's old and new places.
    pub const PLACES: Self = Self("places");
    /// A range of `changes` that is not two commits that resolve.
    pub const RANGE_IS_NOT_TWO_COMMITS: Self = Self(
        "the range is not two commits that resolve, written `<rev>..<rev>`, so no side of the \
         change is read",
    );
    /// A line about a key the guard refuses, ahead of the key.
    pub const REFUSED: Self = Self("refused");
    /// After a class's id, ahead of a removal a start of its seat takes away.
    pub const REMOVES: Self = Self("removes");
    /// The rows now compose the bound seat otherwise than its record holds.
    pub const ROWS_COMPOSE_OTHERWISE: Self =
        Self("the rows now compose this seat otherwise, and a new start takes it");
    /// A place a probe saw a session read the key in.
    pub const SEEN_READ: Self = Self("seen read");
    /// Ahead of a key a stop names.
    pub const SET: Self = Self("set");
    /// The programs a removal never takes changed, none of them shown.
    pub const START_FLOOR_PROGRAMS_CHANGED: Self = Self("`[start] floor_programs` changed");
    /// The directories a removal may reach changed, none of them shown.
    pub const START_REMOVAL_ROOTS_CHANGED: Self = Self("`[start] removal_roots` changed");
    /// Ahead of the host version homma's guarded list was taken at.
    pub const TAKEN_AT_HOST_VERSION: Self =
        Self("taken from the vendor's published list at host version");
    /// A row the earlier commit holds and the later does not.
    pub const TAKEN_OUT: Self = Self("taken out");
    /// A value that is text on either side, neither shown.
    pub const TEXT_CHANGED: Self = Self("text changed");
    /// Between an old value and a new one.
    pub const TO: Self = Self("to");
    /// After a key of the vendor's list no row names and no entry covers.
    pub const UNNAMED_AND_UNCOVERED: Self =
        Self("is named by no row and covered by no guarded entry");
    /// Ahead of a user hook registration added or taken out.
    pub const USER_HOOK_REGISTRATION: Self = Self("user hook registration");
    /// Ahead of a row's old and new value.
    pub const VALUE: Self = Self("value");
    /// A place a person writes.
    pub const WRITTEN_BY_HAND: Self = Self("written by hand");
    /// A place the generator writes.
    pub const WRITTEN_BY_HOMMA: Self = Self("written by homma");

    /// The word of the field `value` is in.
    pub const fn field(value: &SurfaceValue) -> Self {
        Self(value.field())
    }

    /// The host version homma's own guarded list was taken at.
    pub fn host_version() -> Self {
        Self(super::Guarded::shipped().host_version())
    }

    /// The sentence as printed.
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

/// A mark of punctuation of homma's own a line may carry. The set is closed:
/// each is a constant here, and none is made from a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct Mark(&'static str);

impl Mark {
    /// A closing parenthesis and a colon.
    pub const CLOSE_PAREN_COLON: Self = Self("):");
    /// A colon.
    pub const COLON: Self = Self(":");
    /// A comma.
    pub const COMMA: Self = Self(",");
    /// An opening parenthesis.
    pub const OPEN_PAREN: Self = Self("(");
    /// A semicolon.
    pub const SEMICOLON: Self = Self(";");
    /// A backtick, on either side of a row's id.
    pub const TICK: Self = Self("`");

    /// The mark as printed.
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Part {
    Levels(KeyLevels),
    Place(RowPlace),
    Id(RowId),
    KeyPlace(KeyPlace),
    Form(Form),
    Number(i64),
    Flag(bool),
    Count(usize),
    Word(Word),
    Said(Said),
    /// A line of a guarded list, which `changes` alone prints.
    Line(ListLine),
    /// A user hook registration, which `changes` alone prints.
    Registration(UserRegistration),
    /// The event of a hook registration, which `seat given` prints beside a count.
    Event(HookEvent),
    /// The words of the blessing, which `changes` alone prints.
    Blessing(Blessing),
    /// Why a call is denied, which `homma seat denied` alone prints.
    Reason(DenialReason),
    /// The form allowed in the place of a denied call, which `homma seat denied` alone prints.
    Allowed(AllowedForm),
    /// The command a denial refuses, which `homma seat denied` alone prints.
    Command(Command),
    /// Punctuation the next part follows with no space.
    Open(Mark),
    /// Punctuation that follows the part before it with no space.
    Close(Mark),
}

/// One printed line. Built from nothing that can hold a text value: it has no
/// `Default`, no `Deserialize` and no `From` of a text. It serialises as its
/// parts, which is what `--format json` prints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Shown(Vec<Part>);

impl Shown {
    /// A line with nothing on it yet.
    pub const fn line() -> Self {
        Self(Vec::new())
    }

    /// The line with a key's levels after what it holds.
    #[must_use]
    pub fn levels(self, levels: &KeyLevels) -> Self {
        self.with(Part::Levels(levels.clone()))
    }

    /// The line with a row's place after what it holds.
    #[must_use]
    pub fn place(self, place: &RowPlace) -> Self {
        self.with(Part::Place(place.clone()))
    }

    /// The line with a row's id after what it holds.
    #[must_use]
    pub fn id(self, id: &RowId) -> Self {
        self.with(Part::Id(id.clone()))
    }

    /// The line with a place of the five after what it holds.
    #[must_use]
    pub fn key_place(self, place: KeyPlace) -> Self {
        self.with(Part::KeyPlace(place))
    }

    /// The line with a key's form after what it holds.
    #[must_use]
    pub fn form(self, form: Form) -> Self {
        self.with(Part::Form(form))
    }

    /// The line with a surface value after what it holds: a number or a flag
    /// as itself, and every other value by the word of its field, so no text
    /// and no item reaches the line.
    #[must_use]
    pub fn value(self, value: &SurfaceValue) -> Self {
        match value {
            SurfaceValue::Number(n) => self.number(*n),
            SurfaceValue::Flag(b) => self.flag(*b),
            SurfaceValue::Text(_) => self.word(Word::Text),
            SurfaceValue::Items {
                ..
            } => self.word(Word::Items),
            SurfaceValue::Absent => self.word(Word::Absent),
            SurfaceValue::Produced => self.word(Word::Produced),
            SurfaceValue::Secret => self.word(Word::Secret),
        }
    }

    /// The line with a number after what it holds.
    #[must_use]
    pub fn number(self, n: i64) -> Self {
        self.with(Part::Number(n))
    }

    /// The line with a flag after what it holds.
    #[must_use]
    pub fn flag(self, b: bool) -> Self {
        self.with(Part::Flag(b))
    }

    /// The line with a count after what it holds.
    #[must_use]
    pub fn count(self, n: usize) -> Self {
        self.with(Part::Count(n))
    }

    /// The line with a fixed word after what it holds.
    #[must_use]
    pub fn word(self, w: Word) -> Self {
        self.with(Part::Word(w))
    }

    /// The line with a fixed sentence of homma's own after what it holds.
    #[must_use]
    pub fn said(self, words: Said) -> Self {
        self.with(Part::Said(words))
    }

    /// The line with a line of a guarded list after what it holds: its key's
    /// levels, whether it allows or denies, and the item as the list writes
    /// it. `changes` alone takes one, since its list is carried into a commit
    /// message; no other verb prints a list's line.
    #[must_use]
    pub fn list_line(self, line: &ListLine) -> Self {
        self.with(Part::Line(line.clone()))
    }

    /// The line with a user hook registration after what it holds, as it is
    /// registered: its event, its matcher where it has one, its command and
    /// the host's handler fields. `changes` alone takes one.
    #[must_use]
    pub fn registration(self, registration: &UserRegistration) -> Self {
        self.with(Part::Registration(registration.clone()))
    }

    /// The line with the event of a hook registration after what it holds.
    #[must_use]
    pub fn event(self, event: &HookEvent) -> Self {
        self.with(Part::Event(event.clone()))
    }

    /// The line with the words of the blessing, one printed line a line of
    /// the words. `changes` alone takes them.
    #[must_use]
    pub fn blessing(self, blessing: &Blessing) -> Self {
        self.with(Part::Blessing(blessing.clone()))
    }

    /// The line with the reason a denial row gives after what it holds, as the
    /// row writes it. `seat denied` alone takes one.
    #[must_use]
    pub fn reason(self, reason: &DenialReason) -> Self {
        self.with(Part::Reason(reason.clone()))
    }

    /// The line with the form a denial row allows in the place of the denied
    /// call after what it holds, as the row writes it. `seat denied` alone
    /// takes one.
    #[must_use]
    pub fn allowed(self, form: &AllowedForm) -> Self {
        self.with(Part::Allowed(form.clone()))
    }

    /// The line with the command of a call a denial refuses after what it holds,
    /// each control character in it as its escape. `seat denied` alone takes one.
    #[must_use]
    pub fn command(self, command: &Command) -> Self {
        self.with(Part::Command(command.clone()))
    }

    /// The line with punctuation of homma's own that the next part follows
    /// with no space between.
    #[must_use]
    pub fn open(self, mark: Mark) -> Self {
        self.with(Part::Open(mark))
    }

    /// The line with punctuation of homma's own put straight after what it
    /// holds.
    #[must_use]
    pub fn close(self, mark: Mark) -> Self {
        self.with(Part::Close(mark))
    }

    fn with(mut self, part: Part) -> Self {
        self.0.push(part);
        self
    }
}

impl fmt::Display for Shown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut glued = true;
        for part in &self.0 {
            if !glued && !matches!(part, Part::Close(_)) {
                f.write_str(" ")?;
            }
            glued = matches!(part, Part::Open(_));
            match part {
                Part::Levels(l) => write!(f, "{l}")?,
                Part::Place(p) => write!(f, "{p}")?,
                Part::Id(id) => write!(f, "{id}")?,
                Part::KeyPlace(p) => f.write_str(p.as_str())?,
                Part::Form(form) => f.write_str(form.as_str())?,
                Part::Number(n) => write!(f, "{n}")?,
                Part::Flag(b) => write!(f, "{b}")?,
                Part::Count(n) => write!(f, "{n}")?,
                Part::Word(w) => f.write_str(w.as_str())?,
                Part::Said(s) => f.write_str(s.as_str())?,
                Part::Line(l) => {
                    let side = if l.denied() { "deny" } else { "allow" };
                    write!(f, "{} {side} {}", l.key().join("."), l.item())?;
                },
                Part::Registration(r) => registered(f, r)?,
                Part::Event(e) => f.write_str(e.as_str())?,
                Part::Blessing(b) => f.write_str(&b.lines().collect::<Vec<_>>().join("\n"))?,
                Part::Reason(r) => f.write_str(r.as_str())?,
                Part::Allowed(a) => f.write_str(a.as_str())?,
                Part::Command(c) => escaped(f, c.text())?,
                Part::Open(m) | Part::Close(m) => f.write_str(m.as_str())?,
            }
        }
        Ok(())
    }
}

/// `text` with each control character, and each separator of lines that is none, as its escape, so what
/// is printed is one line and moves nothing on the screen it is read on.
fn escaped(f: &mut fmt::Formatter<'_>, text: &str) -> fmt::Result {
    for c in text.chars() {
        if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') {
            write!(f, "{}", c.escape_default())?;
        } else {
            write!(f, "{c}")?;
        }
    }
    Ok(())
}

/// A user hook registration as it is registered: `on` its event, `for` its
/// matcher where it has one, `runs` its command, then each handler field by
/// its name and its value.
fn registered(f: &mut fmt::Formatter<'_>, r: &UserRegistration) -> fmt::Result {
    let reg = r.registration();
    write!(f, "on {}", reg.event())?;
    if let Some(m) = reg.matcher() {
        write!(f, " for {m}")?;
    }
    write!(f, " runs {}", reg.command())?;
    for (field, value) in r.handler() {
        write!(f, " {field} {value}")?;
    }
    Ok(())
}
