//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! A line of homma built from the declarations, for a choice an answer offers, and one the reader
//! takes once it is typed.
//!
//! The command is a type under the trail that reaches it and each flag is a type of the command's
//! own, so the words are the names and spellings the declarations hold. A [`Line`] holds in its type
//! which flags it was given and which operands are left, and a [`Word`] is a text its value type has
//! read, so a line the reader would refuse is refused where it is written: by the build, or by the
//! reading of the word.
//!
//! The module names nothing of the engine, since the fixtures of what the build refuses take the
//! file in by its path.

use std::fmt;
use std::marker::PhantomData;

use kolli::{
    Attached,
    Command,
    CommandSet,
    Cons,
    Count,
    Empty,
    Flag,
    FromArg,
    Needed,
    One,
    Operand,
    Optional,
    Outcome,
    Rest,
    Several,
    Switch,
    Trail,
    Value,
    Values,
};
use kolli_args::{FlagKind, FlagSet, Here, OperandKind, There};

/// A text the value type `V` has read, which is the one way to make one: the reader reads it again
/// when the line is typed, and takes it.
pub struct Word<V> {
    text: String,
    of:   PhantomData<fn() -> V>,
}

/// Why a text is no word.
#[derive(Debug, PartialEq, Eq)]
pub enum Unread<E> {
    /// It holds a NUL, which no argument of a process does.
    Nul,
    /// The value type refused it.
    Refused(E),
}

impl<E: fmt::Display> fmt::Display for Unread<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nul => f.write_str("an argument holds no NUL"),
            Self::Refused(why) => why.fmt(f),
        }
    }
}

impl<E: fmt::Debug + fmt::Display> std::error::Error for Unread<E> {}

impl<V> fmt::Debug for Word<V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Word").field(&self.text).finish()
    }
}

impl<V: FromArg> Word<V> {
    /// `text` as a value of `V`.
    ///
    /// # Errors
    /// `V` refuses the text, or it holds a NUL.
    pub fn read(text: &str) -> Result<Self, Unread<V::Err>> {
        if text.contains('\0') {
            return Err(Unread::Nul);
        }
        match V::from_arg(text) {
            Outcome::Ok(_) => {
                Ok(Self {
                    text: text.to_string(),
                    of:   PhantomData,
                })
            },
            Outcome::Err(why) => Err(Unread::Refused(why)),
        }
    }
}

/// The place of a flag the line may leave out, and was not given.
pub struct Open;
/// The place of a flag that must be given, and was not.
pub struct Owed;
/// The place of a flag no line can give, nor leave out: a command that declares one has no line.
pub struct Barred;
/// The place of a flag the line was given.
pub struct Given;

/// A place a flag can still be given at.
#[diagnostic::on_unimplemented(message = "the flag is given on this line already")]
pub trait Free {}
impl Free for Open {}
impl Free for Owed {}

/// A flag's kind, and the place of such a flag before it is given.
pub trait Placed: FlagKind {
    type Place;
}
impl Placed for Switch {
    type Place = Open;
}
impl<V: FromArg> Placed for Value<V> {
    type Place = Open;
}
impl<V: FromArg> Placed for Attached<V> {
    type Place = Open;
}
impl<V: FromArg, const N: usize> Placed for Values<V, N> {
    type Place = Open;
}
impl<V: FromArg> Placed for Needed<V> {
    type Place = Owed;
}
impl Placed for Count {
    type Place = Barred;
}

/// A flag given with no value.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the frame's first caller offers no switch")
)]
#[diagnostic::on_unimplemented(message = "a flag that takes a value is given one, by `with_value`")]
pub trait Bare: FlagKind {}
impl Bare for Switch {}

/// A flag given with one value, and the type that reads it.
#[diagnostic::on_unimplemented(message = "the flag takes no value a line can give")]
pub trait Valued: FlagKind {
    type Of: FromArg;
}
impl<V: FromArg> Valued for Value<V> {
    type Of = V;
}
impl<V: FromArg> Valued for Attached<V> {
    type Of = V;
}
impl<V: FromArg> Valued for Needed<V> {
    type Of = V;
}

/// The place of the flag `F`, in the state `S`.
pub struct Place<F, S>(PhantomData<(F, S)>);

/// The places of a command's flags before any is given, in the order they are declared.
pub trait Places: FlagSet {
    type Fresh;
}
impl Places for Empty {
    type Fresh = Empty;
}
impl<F: Flag, T: Places> Places for Cons<F, T>
where
    F::Kind: Placed,
{
    type Fresh = Cons<Place<F, <F::Kind as Placed>::Place>, T::Fresh>;
}

/// Giving the flag `F`, found at `I`, the place the compiler infers.
#[diagnostic::on_unimplemented(message = "the command does not declare the flag `{F}`")]
pub trait Give<F, I> {
    /// How the place was before.
    type Was;
    /// The places once it is given.
    type After;
}
impl<F, S, T> Give<F, Here> for Cons<Place<F, S>, T> {
    type After = Cons<Place<F, Given>, T>;
    type Was = S;
}
impl<F, S, T: Give<F, I>, I> Give<F, There<I>> for Cons<S, T> {
    type After = Cons<S, T::After>;
    type Was = T::Was;
}

/// Places with none owed.
#[diagnostic::on_unimplemented(
    message = "a flag that must be given, or that no line can give, is left out of this line"
)]
pub trait Settled {}
impl Settled for Empty {}
impl<F, T: Settled> Settled for Cons<Place<F, Open>, T> {}
impl<F, T: Settled> Settled for Cons<Place<F, Given>, T> {}

/// An operand that takes one word, and the type that reads it.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the frame's first caller takes no operand")
)]
#[diagnostic::on_unimplemented(message = "the operand takes its words at once, by `operands`")]
pub trait Single: OperandKind {
    type Of: FromArg;
}
impl<V: FromArg> Single for One<V> {
    type Of = V;
}
impl<V: FromArg> Single for Optional<V> {
    type Of = V;
}

/// An operand that takes the words left, the type that reads them, and how many it takes.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the frame's first caller takes no operand")
)]
#[diagnostic::on_unimplemented(message = "the operand takes one word, by `operand`")]
pub trait Tail: OperandKind {
    type Of: FromArg;
    const LEAST: usize;
    const MOST: usize;
}
impl<V: FromArg, const N: usize> Tail for Rest<V, N> {
    type Of = V;

    const LEAST: usize = 0;
    const MOST: usize = N;
}
impl<V: FromArg, const N: usize> Tail for Several<V, N> {
    type Of = V;

    const LEAST: usize = 1;
    const MOST: usize = N;
}

/// An operand a line may leave out.
#[diagnostic::on_unimplemented(
    message = "a line may not leave out an operand of the kind `{Self}`"
)]
pub trait Omitted {}
impl<V> Omitted for Optional<V> {}
impl<V, const N: usize> Omitted for Rest<V, N> {}

/// Operands left of which none must be given.
#[diagnostic::on_unimplemented(
    message = "an operand that must be given, or that no line can give, is left of this line"
)]
pub trait Filled {}
impl Filled for Empty {}
impl<O: Operand, T: Filled> Filled for Cons<O, T> where O::Kind: Omitted {}

/// The root command of a tool, whose name a line begins with.
///
/// Said of the root by the tool, since a command does not know what holds it.
#[diagnostic::on_unimplemented(message = "the trail ends at `{Self}`, which is not the root")]
pub trait Root: Command {}

/// A set of commands that holds `C`, at the place `I` the compiler infers.
#[diagnostic::on_unimplemented(message = "a command on the trail does not hold `{C}`")]
pub trait Holds<C, I> {}
impl<C, T> Holds<C, Here> for Cons<C, T> {}
impl<C, H, T: Holds<C, I>, I> Holds<C, There<I>> for Cons<H, T> {}

/// A trail that reaches `C`: its nearest command holds `C`, each command on it is held by the next,
/// and the last is the root.
#[diagnostic::on_unimplemented(
    message = "the trail does not reach `{C}` from the root, or it is the root, whose flags are the caller's to give"
)]
pub trait Reaches<C, I>: Trail {}
impl<C, R: Root, I> Reaches<C, I> for Cons<R, Empty>
where
    R::Flags: FlagSet,
    R::Sub: Holds<C, I>,
{
}
impl<C, N: Command, U: Command, P: Trail, I, J> Reaches<C, (I, J)> for Cons<N, Cons<U, P>>
where
    N::Flags: FlagSet,
    U::Flags: FlagSet,
    N::Sub: Holds<C, I>,
    Cons<U, P>: Reaches<N, J>,
{
}

/// The line that runs the command `C`, reached by the trail `P`, with the places of its flags in `G`
/// and the operands left to give in `O`.
pub struct Line<
    C: Command,
    P,
    G = <<C as Command>::Flags as Places>::Fresh,
    O = <C as Command>::Operands,
> where
    C::Flags: Places,
{
    flags:    Vec<String>,
    operands: Vec<String>,
    #[expect(clippy::type_complexity, reason = "the four parameters and nothing else")]
    of:       PhantomData<fn() -> (C, P, G, O)>,
}

impl<C: Command, P> Line<C, P>
where
    C::Flags: Places,
{
    /// The command named bare.
    #[must_use]
    pub fn new<I>() -> Self
    where
        P: Reaches<C, I>,
    {
        Self {
            flags:    Vec::new(),
            operands: Vec::new(),
            of:       PhantomData,
        }
    }
}

impl<C: Command, P, G, O> Line<C, P, G, O>
where
    C::Flags: Places,
{
    /// The line under other places and other operands left.
    fn now<H, Q>(self) -> Line<C, P, H, Q> {
        Line {
            flags:    self.flags,
            operands: self.operands,
            of:       PhantomData,
        }
    }

    /// With the switch `F`.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the frame's first caller offers no switch")
    )]
    #[must_use]
    pub fn with<F: Flag, I>(mut self) -> Line<C, P, G::After, O>
    where
        F::Kind: Bare,
        G: Give<F, I, Was: Free>,
    {
        self.flags.push(format!("--{}", F::LONG));
        self.now()
    }

    /// With the flag `F` and its value, written onto it: the reader takes no separated value that
    /// opens with a dash.
    #[must_use]
    pub fn with_value<F: Flag, I>(
        mut self,
        value: Word<<F::Kind as Valued>::Of>,
    ) -> Line<C, P, G::After, O>
    where
        F::Kind: Valued,
        G: Give<F, I, Was: Free>,
    {
        self.flags.push(format!("--{}={}", F::LONG, value.text));
        self.now()
    }
}

impl<C: Command, P, G, O: Operand, T> Line<C, P, G, Cons<O, T>>
where
    C::Flags: Places,
{
    /// With `word` as the next operand.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the frame's first caller takes no operand")
    )]
    #[must_use]
    pub fn operand(mut self, word: Word<<O::Kind as Single>::Of>) -> Line<C, P, G, T>
    where
        O::Kind: Single,
    {
        self.operands.push(word.text);
        self.now()
    }

    /// With `words` as the operands left, all of them.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the frame's first caller takes no operand")
    )]
    #[must_use]
    pub fn operands<const K: usize>(
        mut self,
        words: [Word<<O::Kind as Tail>::Of>; K],
    ) -> Line<C, P, G, T>
    where
        O::Kind: Tail,
    {
        const {
            assert!(
                K >= <O::Kind as Tail>::LEAST,
                "the command takes at least one word here"
            );
            assert!(
                K <= <O::Kind as Tail>::MOST,
                "the command takes no more words than its bound"
            );
        }
        self.operands.extend(words.map(|word| word.text));
        self.now()
    }
}

/// A line written out, as it is typed into a shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typed(String);

impl fmt::Display for Typed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl<C: Command, P: Trail, G, O> Line<C, P, G, O>
where
    C::Flags: Places,
{
    /// The words of the line, the program's name first: the commands from the root down, the flags,
    /// and the operands, after `--` where one of them opens with a dash, or could be read as the
    /// name of a command under this one.
    fn words(&self) -> Vec<String> {
        let mut words: Vec<String> = <Cons<C, P> as Trail>::TRAIL
            .iter()
            .map(|name| (*name).to_string())
            .collect();
        words.reverse();
        words.extend(self.flags.iter().cloned());
        let holds_commands = *<C::Sub as CommandSet>::LEN != 0;
        let dashed = self.operands.iter().any(|word| word.starts_with('-'));
        if dashed || (holds_commands && !self.operands.is_empty()) {
            words.push("--".to_string());
        }
        words.extend(self.operands.iter().cloned());
        words
    }

    /// The line as it is typed into a shell.
    #[must_use]
    pub fn typed(&self) -> Typed
    where
        G: Settled,
        O: Filled,
    {
        let words: Vec<String> = self.words().iter().map(|word| quoted(word)).collect();
        Typed(words.join(" "))
    }
}

/// `word` as a shell reads it back whole, on one line: as it is where it holds nothing a shell reads
/// as more than itself, else in single quotes, a single quote inside written `'\''`, and with a
/// control character in it as `$'...'`, that character spelled out.
fn quoted(word: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c);
    if !word.is_empty() && word.chars().all(plain) {
        return word.to_string();
    }
    if !word.chars().any(char::is_control) {
        return format!("'{}'", word.replace('\'', "'\\''"));
    }
    let mut out = String::from("$'");
    for c in word.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                for byte in c.encode_utf8(&mut [0; 4]).bytes() {
                    out.push_str(&format!("\\x{byte:02x}"));
                }
            },
            c => out.push(c),
        }
    }
    out.push('\'');
    out
}

#[cfg(test)]
mod tests {
    use kolli::{Number, Text, set};

    use super::*;
    use crate::cli::recording::ran;
    use crate::cli::values::{AtLeastOne, FilePath};
    use crate::cli::{Homma, sample, what};

    fn text(text: &str) -> Word<Text> {
        Word::read(text).unwrap()
    }

    // Mutation that fails it: the trail written nearest first, which gives `sample homma`, or a
    // value put after its flag as a word of its own.
    #[test]
    fn a_line_names_the_commands_from_the_root_and_writes_a_value_onto_its_flag() {
        let line = Line::<sample::Sample, set![Homma]>::new()
            .with_value::<sample::Lines, _>(Word::read("40").unwrap());
        assert_eq!(line.words(), ["homma", "sample", "--lines=40"]);
        assert_eq!(line.typed().to_string(), "homma sample --lines=40");
    }

    // Mutation that fails it: no `--` before an operand that opens with a dash, which the reader
    // takes for a flag, or a value cut at its space.
    #[test]
    fn a_line_is_read_back_by_the_reader_as_the_words_it_was_built_of() {
        let line = Line::<what::What, set![Homma]>::new()
            .with::<what::NoMock, _>()
            .with_value::<what::Brief, _>(Word::read("a b").unwrap())
            .operands([text("-x y"), text("land")]);
        let words = line.words();
        let after: Vec<&str> = words[1 ..].iter().map(String::as_str).collect();
        let seen = ran(&after);
        assert_eq!(seen.ran, "what");
        assert!(seen.on("no-mock"));
        assert_eq!(seen.one("brief"), Some("a b"));
        assert_eq!(seen.all("word"), ["-x y", "land"]);
    }

    /// What the reader ran of `words`, the program's name first among them.
    fn read_back(words: &[String]) -> crate::cli::recording::Seen {
        let after: Vec<&str> = words[1 ..].iter().map(String::as_str).collect();
        ran(&after)
    }

    // Mutation that fails it: a flag of either kind written with its value as a word of its own, or
    // the operands written in another order than they were given.
    #[test]
    fn a_needed_and_an_attached_flag_and_each_kind_of_operand_are_read_back() {
        use crate::cli::{ask, local, summarise};

        let line = Line::<summarise::Summarise, set![Homma]>::new()
            .with_value::<summarise::Brief, _>(text("what is kept"))
            .operand(Word::read("-a file").unwrap());
        let seen = read_back(&line.words());
        assert_eq!(
            (seen.ran, seen.one("brief")),
            ("summarise", Some("what is kept"))
        );
        assert_eq!(seen.one("file"), Some("-a file"));

        let line = Line::<local::Set, set![local::Local, Homma]>::new()
            .operand(Word::read("tools.msg.as").unwrap())
            .operand(Word::read("a name").unwrap());
        let seen = read_back(&line.words());
        assert_eq!(seen.ran, "local set");
        assert_eq!(seen.one(local::Key::NAME), Some("tools.msg.as"));
        assert_eq!(seen.one(local::Setting::NAME), Some("a name"));

        let line = Line::<ask::Ask, set![Homma]>::new().operands([text("which"), text("one")]);
        let seen = read_back(&line.words());
        assert_eq!(seen.ran, "ask");
        assert_eq!(seen.all("question"), ["which", "one"]);

        #[cfg(feature = "search")]
        {
            use crate::cli::search;

            let line = Line::<search::Search, set![Homma]>::new()
                .with_value::<search::Spoken, _>(text("false"));
            let seen = read_back(&line.words());
            assert_eq!(seen.ran, "search");
            assert_eq!(seen.search.unwrap().spoken.as_deref(), Some("false"));
        }
    }

    // Mutation that fails it: `--` written only before a word that opens with a dash, under which an
    // operand that is a command's name runs that command.
    #[test]
    fn an_operand_named_as_a_command_beside_it_is_an_operand() {
        use crate::cli::release::versions::Versions;
        use crate::cli::release::{Release, Repo};

        let line =
            Line::<Versions, set![Release, Homma]>::new().operand(Word::read("plan").unwrap());
        let words = line.words();
        assert_eq!(words, ["homma", "release", "versions", "--", "plan"]);
        let after: Vec<&str> = words[1 ..].iter().map(String::as_str).collect();
        let seen = ran(&after);
        assert_eq!(seen.ran, "release versions");
        assert_eq!(seen.one(<Repo as Operand>::NAME), Some("plan"));
    }

    // Mutation that fails it: a word made of any text, which the reader refuses once it is typed.
    #[test]
    fn a_text_its_value_type_refuses_and_one_with_a_nul_make_no_word() {
        assert!(matches!(
            Word::<Number>::read("many"),
            Err(Unread::Refused(_))
        ));
        assert!(matches!(
            Word::<AtLeastOne>::read("0"),
            Err(Unread::Refused(_))
        ));
        assert!(matches!(
            Word::<FilePath>::read(""),
            Err(Unread::Refused(_))
        ));
        assert!(matches!(Word::<Text>::read("a\0b"), Err(Unread::Nul)));
        assert!(Word::<Text>::read("").is_ok());
    }

    // Mutation that fails it: a quote inside a word closed and not opened again, a `$` or a glob
    // left where a shell expands it, or a newline left as it is, which is two lines.
    #[cfg(unix)]
    #[test]
    fn a_typed_line_is_one_line_a_shell_reads_back_as_the_words_it_was_built_of() {
        let line = Line::<what::What, set![Homma]>::new()
            .with_value::<what::Brief, _>(Word::read("a b's $HOME *").unwrap())
            .operands([
                text("-x y"),
                text("it's \"so\""),
                text("two\nlines, a \\n, it's\t\u{1b}[1m \u{85}7"),
            ]);
        let typed = line.typed().to_string();
        assert!(!typed.chars().any(char::is_control), "{typed:?}");
        let script = format!("printf '%s\\0' {typed}");
        let out = std::process::Command::new("bash")
            .args(["--noprofile", "--norc", "-c", &script])
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let mut read: Vec<&str> = std::str::from_utf8(&out.stdout)
            .unwrap()
            .split('\0')
            .collect();
        assert_eq!(read.pop(), Some(""));
        assert_eq!(read, line.words());
    }

    // Mutation that fails it: a word with a space, a quote or a `$` left bare, which a shell reads
    // as two words, an open string or a variable.
    #[test]
    fn a_word_a_shell_would_read_as_more_than_itself_is_in_single_quotes() {
        assert_eq!(quoted("plain-word_1./x=y"), "plain-word_1./x=y");
        assert_eq!(quoted("two words"), "'two words'");
        assert_eq!(quoted("it's"), "'it'\\''s'");
        assert_eq!(quoted("$HOME"), "'$HOME'");
        assert_eq!(quoted("a*"), "'a*'");
        assert_eq!(quoted("a\nb"), "$'a\\nb'");
        assert_eq!(quoted(""), "''");
    }
}
