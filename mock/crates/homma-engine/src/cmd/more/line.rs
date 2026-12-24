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
    FlagKind,
    FlagSet,
    FromArg,
    Handler,
    Here,
    Needed,
    One,
    Operand,
    OperandKind,
    Optional,
    Outcome,
    Rest,
    Switch,
    There,
    Trail,
    Value,
    Values,
};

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
#[diagnostic::on_unimplemented(message = "a flag that takes a value is given one, by `with_value`")]
pub trait Bare: FlagKind {}
impl Bare for Switch {}

/// A flag given with one value, and the type that reads it.
#[diagnostic::on_unimplemented(
    message = "the flag takes no value by `with_value`: one given many times is given it by `with_one_of`"
)]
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

/// A flag that may be given many times, up to a bound, and the type that reads each value.
#[diagnostic::on_unimplemented(message = "the flag is not one that is given many times")]
pub trait Repeated: FlagKind {
    type Of: FromArg;
    const MOST: usize;
}
impl<V: FromArg, const N: usize> Repeated for Values<V, N> {
    type Of = V;

    const MOST: usize = N;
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

/// Places of which a line can give or leave out each: none is barred.
#[diagnostic::on_unimplemented(message = "a command with a counted flag has no line")]
pub trait Lined {}
impl Lined for Empty {}
impl<F, T: Lined> Lined for Cons<Place<F, Open>, T> {}
impl<F, T: Lined> Lined for Cons<Place<F, Owed>, T> {}

/// Places with none owed.
#[diagnostic::on_unimplemented(message = "a flag that must be given is left out of this line")]
pub trait Settled {}
impl Settled for Empty {}
impl<F, T: Settled> Settled for Cons<Place<F, Open>, T> {}
impl<F, T: Settled> Settled for Cons<Place<F, Given>, T> {}

/// An operand that takes one word, and the type that reads it.
#[diagnostic::on_unimplemented(
    message = "the operand takes no single word: a list is given its words by `operands`"
)]
pub trait Single: OperandKind {
    type Of: FromArg;
}
impl<V: FromArg> Single for One<V> {
    type Of = V;
}
impl<V: FromArg> Single for Optional<V> {
    type Of = V;
}

/// An operand that takes the words of a list, up to a bound, and the type that reads each.
#[diagnostic::on_unimplemented(message = "the operand takes no list of words")]
pub trait Listed: OperandKind {
    type Of: FromArg;
    const MOST: usize;
}
impl<V: FromArg, const N: usize> Listed for Rest<V, N> {
    type Of = V;

    const MOST: usize = N;
}

/// More words than the declaration of a list has room for, which the reader refuses a line over.
#[derive(Debug, PartialEq, Eq)]
pub struct Crowded {
    pub given: usize,
    pub most:  usize,
}

impl fmt::Display for Crowded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} words are given to a list of {} at most",
            self.given, self.most
        )
    }
}

impl std::error::Error for Crowded {}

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
/// Said with the handler that reads the tool's lines, whose own root it is, so a group cannot be said to be
/// one.
#[diagnostic::on_unimplemented(message = "the trail ends at `{Self}`, which is not the root")]
pub trait Root: Command + Sized {
    type ReadBy: Handler<Root = Self>;
}

/// A set of commands that holds `C`, at the place `I` the compiler infers.
#[diagnostic::on_unimplemented(message = "a command on the trail does not hold `{C}`")]
pub trait Holds<C, I> {}
impl<C, T> Holds<C, Here> for Cons<C, T> {}
impl<C, H, T: Holds<C, I>, I> Holds<C, There<I>> for Cons<H, T> {}

/// A trail that reaches `C`: its nearest command holds `C`, each command on it is held by the next,
/// and the last is the root.
#[diagnostic::on_unimplemented(
    message = "the trail does not reach `{C}` from the root, or it is the root, whose flags no verb gives"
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

/// The flag `F` with its value written onto it: the reader takes no separated value that opens with a
/// dash.
fn valued<F: Flag, V>(value: &Word<V>) -> String {
    format!("--{}={}", F::LONG, value.text)
}

/// A flag of the root with its value, which a line is written out under and not built with: the root
/// is on every trail, and what its flags say is the call's and no verb's, so the frame alone reaches it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Above(String);

impl Above {
    /// The flag `F` of the root `R` with `value`.
    #[must_use]
    pub(super) fn of<R: Root, F: Flag, I>(value: &Word<<F::Kind as Valued>::Of>) -> Self
    where
        F::Kind: Valued,
        R::Flags: Places,
        <R::Flags as Places>::Fresh: Give<F, I, Was: Free>,
    {
        Self(valued::<F, _>(value))
    }
}

/// What a line holds in its type alone: the command, its trail, the places of its flags and the
/// operands left.
type Held<C, P, G, O> = PhantomData<fn() -> (C, P, G, O)>;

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
    of:       Held<C, P, G, O>,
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
        <C::Flags as Places>::Fresh: Lined,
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
    #[must_use]
    pub fn with<F: Flag, I>(mut self) -> Line<C, P, G::After, O>
    where
        F::Kind: Bare,
        G: Give<F, I, Was: Free>,
    {
        self.flags.push(format!("--{}", F::LONG));
        self.now()
    }

    /// With the flag `F` and its value.
    #[must_use]
    pub fn with_value<F: Flag, I>(
        mut self,
        value: Word<<F::Kind as Valued>::Of>,
    ) -> Line<C, P, G::After, O>
    where
        F::Kind: Valued,
        G: Give<F, I, Was: Free>,
    {
        self.flags.push(valued::<F, _>(&value));
        self.now()
    }

    /// With the flag `F`, which may be given many times, given once.
    #[must_use]
    pub fn with_one_of<F: Flag, I>(
        mut self,
        value: Word<<F::Kind as Repeated>::Of>,
    ) -> Line<C, P, G::After, O>
    where
        F::Kind: Repeated,
        G: Give<F, I, Was: Free>,
    {
        const { assert!(<F::Kind as Repeated>::MOST > 0, "the list has no room") };
        self.flags.push(valued::<F, _>(&value));
        self.now()
    }
}

impl<C: Command, P, G, O: Operand, T> Line<C, P, G, Cons<O, T>>
where
    C::Flags: Places,
{
    /// With `word` as the next operand.
    #[must_use]
    pub fn operand(mut self, word: Word<<O::Kind as Single>::Of>) -> Line<C, P, G, T>
    where
        O::Kind: Single,
    {
        self.operands.push(word.text);
        self.now()
    }

    /// With `words` as the list the next operand takes.
    ///
    /// # Errors
    /// They are more than the declaration has room for.
    pub fn operands(
        mut self,
        words: Vec<Word<<O::Kind as Listed>::Of>>,
    ) -> Result<Line<C, P, G, T>, Crowded>
    where
        O::Kind: Listed,
    {
        let (given, most) = (words.len(), <O::Kind as Listed>::MOST);
        if given > most {
            return Err(Crowded {
                given,
                most,
            });
        }
        self.operands
            .extend(words.into_iter().map(|word| word.text));
        Ok(self.now())
    }
}

/// A line written out, as it is typed into a shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Typed {
    /// The names of the commands, from the root down.
    names: String,
    /// Each word after them.
    after: Vec<String>,
}

impl Typed {
    /// The line with `flag` on it where there is one. It stands after the names, so the line still
    /// begins with the root and the verb, and before the words the line was built with, so before
    /// any `--` among them.
    #[must_use]
    pub(super) fn under(mut self, flag: Option<&Above>) -> Self {
        if let Some(Above(word)) = flag {
            self.after.insert(0, quoted(word));
        }
        self
    }
}

impl fmt::Display for Typed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.names)?;
        self.after.iter().try_for_each(|word| write!(f, " {word}"))
    }
}

impl<C: Command, P: Trail, G, O> Line<C, P, G, O>
where
    C::Flags: Places,
{
    /// The names of the commands, from the root down, which is the program's own.
    fn names() -> Vec<String> {
        let mut names: Vec<String> = <Cons<C, P> as Trail>::TRAIL
            .iter()
            .map(|name| (*name).to_string())
            .collect();
        names.reverse();
        names
    }

    /// The words after the names: the flags, and the operands, after `--` where one of them opens
    /// with a dash, or could be read as the name of a command under this one.
    fn after(&self) -> Vec<String>
    where
        G: Settled,
        O: Filled,
    {
        let mut words = self.flags.clone();
        let holds_commands = <C::Sub as CommandSet>::LEN.host() != 0;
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
        let quoted = |words: Vec<String>| words.iter().map(|word| quoted(word)).collect();
        let names: Vec<String> = quoted(Self::names());
        Typed {
            names: names.join(" "),
            after: quoted(self.after()),
        }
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
#[path = "line_tests.rs"]
mod tests;
