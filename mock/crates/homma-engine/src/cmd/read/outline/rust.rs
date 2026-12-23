//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Rust, read by murre, which nothing else here names.
//!
//! murre reads a text into a tree in memory its caller lends, and a lend too small says how much was
//! wanted, so each store is asked for once with none and then lent whole.

use std::borrow::Cow;
use std::collections::HashSet;
use std::marker::PhantomData;

use murre_core::count::{count, count_of, index};
use murre_core::{
    Count,
    Cut,
    EOF,
    Field,
    Flags,
    Fuel,
    Input,
    Item,
    Items,
    Kind,
    Lexeme,
    Mark,
    Marks,
    Outline,
    OutlineKind,
    Slot,
    Span,
    Stop,
    Text,
    Tree,
    Trivia,
    outline,
    read,
};
use murre_rust::kind::{
    ASSOC_ITEMS,
    ATTR,
    DOC_COMMENT,
    EXTERN_ITEMS,
    GENERIC_ARGS,
    GENERICS,
    ITEMS,
    MACRO_CALL,
    NAME,
    RECORD_FIELDS,
    STRUCT,
    TOKEN_TREE,
    TYPE_ANCHOR,
};
use murre_rust::tok::{INNER_DOC_COMMENT, OUTER_DOC_COMMENT, SHEBANG, WHITESPACE};
use murre_rust::{Lexed, Rust as Table, Short, lex, outline as kinds};

use super::{Declared, Lines, Outlined, Unread};

pub struct Rust;

impl Outlined for Rust {
    const ENDINGS: &'static [&'static str] = &[".rs"];
    const NAME: &'static str = "Rust 2024";

    fn declared(text: &str) -> Result<Vec<Declared>, Unread> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let text = if text.ends_with('\n') {
            Cow::Borrowed(text)
        } else {
            Cow::Owned(format!("{text}\n"))
        };
        let stores = Stores::of(&text)?;
        let open = stores.open();
        let mut slots = Vec::new();
        match (open, stores.tree(&mut slots)) {
            (None, Ok(tree)) => declared(&tree, stores.text),
            // An error before the place where it opens is the first.
            (Some(open), Err(Unread::Error(line))) => Err(Unread::Error(line.min(open))),
            (Some(open), Ok(_)) => Err(Unread::Error(open)),
            // What stopped the parser stands before whatever it did not read.
            (_, Err(why)) => Err(why),
        }
    }
}

/// murre's kind `K`, its attributes counted to its docs, so that its declaration is what follows them; and
/// with no body where it is not `BODIED`, so that the declaration goes to its end.
struct Of<K, const BODIED: bool = true>(PhantomData<K>);

impl<K: OutlineKind<Lang = Table>, const BODIED: bool> OutlineKind for Of<K, BODIED> {
    type Lang = Table;

    const BODY: Field = if BODIED { K::BODY } else { Field::Absent };
    const DOCS: Field = Field::Across(&[DOC_COMMENT, ATTR]);
    const KIND: Kind = K::KIND;
    const NAME: Field = K::NAME;
}

/// A struct, which a tuple one is to its end, since a `where` stands after its fields.
struct Struct;

impl OutlineKind for Struct {
    type Lang = Table;

    const BODY: Field = Field::First(&[RECORD_FIELDS]);
    const DOCS: Field = Field::Absent;
    const KIND: Kind = STRUCT;
    const NAME: Field = Field::First(&[NAME]);
}

/// A macro called, wherever it stands. [`called`] tells the calls that are items.
struct Call;

impl OutlineKind for Call {
    type Lang = Table;

    const BODY: Field = Field::First(&[TOKEN_TREE]);
    const DOCS: Field = Field::Absent;
    const KIND: Kind = MACRO_CALL;
    const NAME: Field = Field::Absent;
}

/// The items an outline has a line for, and the macro calls that are none.
struct Declarations;

impl Outline for Declarations {
    type Lang = Table;

    const MARKS: &'static [Mark<Table>] = &[
        Mark::of::<Of<kinds::Fn>>(),
        Mark::of::<Of<Struct>>(),
        Mark::of::<Of<kinds::Union>>(),
        Mark::of::<Of<kinds::Enum>>(),
        Mark::of::<Of<kinds::Trait>>(),
        Mark::of::<Of<kinds::Impl>>(),
        Mark::of::<Of<kinds::TypeAlias, false>>(),
        Mark::of::<Of<kinds::Const>>(),
        Mark::of::<Of<kinds::Static>>(),
        Mark::of::<Of<kinds::Module>>(),
        Mark::of::<Of<kinds::ExternBlock>>(),
        Mark::of::<Of<kinds::MacroRules>>(),
        Mark::of::<Of<kinds::MacroDef>>(),
        Mark::of::<Of<Call>>(),
    ];
}

const _: Marks<Declarations> = <Declarations as Outline>::CHECKED_MARKS;

const NONE: Count = count(0);

/// A text and what its tokens are written in.
struct Stores<'t> {
    text:    Text<'t>,
    lexemes: Vec<Lexeme>,
    trivia:  Vec<Trivia>,
    cuts:    Vec<Cut>,
}

impl<'t> Stores<'t> {
    fn of(text: &'t str) -> Result<Self, Unread> {
        let text = Result::from(Text::new(text)).map_err(|_| Unread::TooMuch)?;
        let asked: Result<Lexed, Short> = lex(text, &mut [][..], &mut [][..], &mut [][..]).into();
        // A text has the lexeme of its end at the least, so a lend of none is always too small.
        let Err(short) = asked else {
            return Err(Unread::TooMuch);
        };
        let trivia = Trivia {
            tok:   EOF,
            len:   NONE,
            flags: Flags::NONE,
        };
        let cut = Cut {
            lexeme: NONE,
            at:     NONE,
        };
        let mut stores = Self {
            text,
            lexemes: vec![Lexeme::end(NONE); short.lexemes.wanted],
            trivia: vec![trivia; short.trivia.wanted],
            cuts: vec![cut; short.cuts.wanted],
        };
        Result::from(lex(
            text,
            &mut stores.lexemes[..],
            &mut stores.trivia[..],
            &mut stores.cuts[..],
        ))
        .map_err(|_| Unread::TooMuch)?;
        Ok(stores)
    }

    /// The line where what is never closed in the text opens, where something is not. The text ends its last
    /// line, and murre takes a comment and a string that go on to the end for whole ones, so the end of that
    /// line is theirs then and not the last thing read.
    fn open(&self) -> Option<usize> {
        let end = self.lexemes.last()?;
        let last = match self.trivia[index(end.trivia) ..].last() {
            Some(trivia) if trivia.tok == WHITESPACE => return None,
            Some(trivia) => trivia.len,
            None => {
                let last = self.lexemes.iter().rev().nth(1)?;
                if last.tok == SHEBANG {
                    return None;
                }
                last.len
            },
        };
        let text = self.text.str();
        Some(Newlines::of(text).line(text.len() - index(last)))
    }

    /// The tree of the text, written in `slots`.
    fn tree<'s>(&self, slots: &'s mut Vec<Slot>) -> Result<Tree<'s>, Unread> {
        let input = Input::new(self.text, &self.lexemes, &self.trivia, &self.cuts);
        let input = Result::from(input).map_err(|_| Unread::TooMuch)?;
        // As much as there is, since the table of a language is checked to take a token in every loop.
        let fuel = Fuel(count(u32::MAX));
        match read::<Table>(input, &mut [][..], fuel).stop.into() {
            Some(Stop::Full(short)) => slots.resize(short.wanted, Slot::EMPTY),
            stop => return Err(why(stop)),
        }
        let read = read::<Table>(input, &mut slots[..], fuel);
        // An error met before a stop is what is wrong with the text, and may be what stopped the read.
        if read.errors != NONE {
            return Err(Unread::Error(self.first_error(input)));
        }
        match read.stop.into() {
            None => Ok(read.tree),
            stop => Err(why(stop)),
        }
    }

    /// The line of the first error in `input`, which has one.
    ///
    /// murre counts every error and gives some no place in the tree, so what is asked is how much fuel the
    /// first takes, and which token is at hand when that has run out.
    fn first_error(&self, input: Input<'_>) -> usize {
        let under = |fuel: u32| read::<Table>(input, &mut [][..], Fuel(count(fuel)));
        let fails = |fuel: u32| under(fuel).errors != NONE;
        let mut enough = 1;
        while enough < u32::MAX && !fails(enough) {
            enough = enough.saturating_mul(2);
        }
        let mut short = enough / 2;
        while enough - short > 1 {
            let half = short + (enough - short) / 2;
            if fails(half) {
                enough = half;
            } else {
                short = half;
            }
        }
        // At the end there is no token to name, and the last one is where the text stopped short.
        let last = self.lexemes.len().saturating_sub(2);
        let at = index(under(enough).taken).min(last);
        let bytes = |lens: &mut dyn Iterator<Item = Count>| lens.map(index).sum::<usize>();
        let start = bytes(&mut self.lexemes[.. at].iter().map(|lexeme| lexeme.len))
            + bytes(
                &mut self.trivia[.. input.run(at).1]
                    .iter()
                    .map(|trivia| trivia.len),
            );
        Newlines::of(self.text.str()).line(start)
    }
}

fn why(stop: Option<Stop>) -> Unread {
    match stop {
        Some(Stop::TooDeep | Stop::Marks | Stop::Calls) => Unread::TooDeep,
        Some(Stop::Halted) => Unread::NoForm,
        Some(Stop::Full(_) | Stop::Fuel) | None => Unread::TooMuch,
    }
}

fn is_node(slot: &Slot, kind: Kind) -> bool {
    !slot.is_leaf().get() && slot.kind() == kind
}

/// Where the lines of a text end.
struct Newlines(Vec<usize>);

impl Newlines {
    fn of(text: &str) -> Self {
        Self(text.match_indices('\n').map(|(at, _)| at).collect())
    }

    /// The line the byte `at` is on, from one.
    fn line(&self, at: usize) -> usize {
        self.0.partition_point(|end| *end < at) + 1
    }
}

/// The items of `tree`, which was read of `text`, in the order they stand.
fn declared(tree: &Tree<'_>, text: Text<'_>) -> Result<Vec<Declared>, Unread> {
    let slots = tree.slots();
    let mut open = vec![NONE; slots.len()];
    let mut lent = Vec::new();
    // Once with none, for how many there are.
    for _ in 0 .. 2 {
        let mut items = Items::new(&mut lent[..]);
        Result::from(outline::<Declarations>(tree, &mut open[..], &mut items))
            .map_err(|_| Unread::TooMuch)?;
        if let Err(short) = Result::from(items.written()) {
            lent.resize(short.wanted, Item::EMPTY);
        }
    }
    // In the text itself, a module, an impl, a trait or an extern block, where an item may stand.
    let called = children(
        tree,
        |at| at + 1 == slots.len() || is_one_of(&slots[at], &[ITEMS, ASSOC_ITEMS, EXTERN_ITEMS]),
        |slot| is_node(slot, MACRO_CALL),
    );
    // The angle brackets, which a comparison has the same marks as.
    let angles = children(
        tree,
        |at| is_one_of(&slots[at], &[GENERICS, GENERIC_ARGS, TYPE_ANCHOR]),
        |slot| slot.is_leaf().get(),
    );
    lent.retain(|item| item.kind != MACRO_CALL || called.contains(&item.span.start.at()));
    let leaves: Vec<Slot> = slots
        .iter()
        .copied()
        .filter(|slot| slot.is_leaf().get())
        .collect();
    let newlines = Newlines::of(text.str());
    // The outline gives an item before those inside it, and of two beside each other the later first.
    lent.sort_by_key(|item| (item.span.start.at(), index(item.depth)));
    Ok(lent
        .iter()
        .map(|item| {
            // murre keeps the plain comments before an item with it.
            let first = leaves[from(&leaves, item.span.start.at()) ..]
                .iter()
                .find(|leaf| !leaf.is_trivia().get())
                .map_or(item.span.start, |leaf| leaf.span().start);
            Declared {
                lines:       Lines {
                    first: newlines.line(first.at()),
                    last:  newlines.line(item.span.end.at()),
                },
                depth:       index(item.depth),
                declaration: declaration(item, &leaves, &angles, text),
            }
        })
        .collect())
}

/// Where each child of the nodes of `tree` that `holds` takes begins, for the children that `takes` takes.
fn children(
    tree: &Tree<'_>,
    holds: impl Fn(usize) -> bool,
    takes: impl Fn(&Slot) -> bool,
) -> HashSet<usize> {
    let slots = tree.slots();
    (0 .. slots.len())
        .filter(|at| holds(*at))
        .flat_map(|at| tree.children_back(count_of(at)))
        .map(|child| &slots[index(child)])
        .filter(|slot| takes(slot))
        .map(|slot| slot.span().start.at())
        .collect()
}

/// Whether `slot` is a node of one of `kinds`.
fn is_one_of(slot: &Slot, kinds: &[Kind]) -> bool {
    kinds.iter().any(|kind| is_node(slot, *kind))
}

/// The place in `leaves` of the first that starts at the byte `at` or after it.
fn from(leaves: &[Slot], at: usize) -> usize {
    leaves.partition_point(|leaf| leaf.span().start.at() < at)
}

/// What `item` is declared as: its tokens after its docs and attributes and before its body, with a space
/// where the text has one or a comment or docs between two of them, and none inside a bracket at either end or
/// before the mark of a macro called.
fn declaration(item: &Item, leaves: &[Slot], angles: &HashSet<usize>, text: Text<'_>) -> String {
    let (docs, body): (Option<Span>, Option<Span>) = (item.docs.into(), item.body.into());
    let start = docs.map_or(item.span.start, |docs| docs.end).at();
    let end = body.map_or(item.span.end, |body| body.start).at();
    let mut said = String::new();
    // Whether something stands between the last token and the next, and whether the last opened a bracket.
    let (mut gap, mut opened) = (false, false);
    for leaf in &leaves[from(leaves, start) .. from(leaves, end)] {
        if leaf.is_trivia().get() || matches!(leaf.tok(), OUTER_DOC_COMMENT | INNER_DOC_COMMENT) {
            gap = true;
            continue;
        }
        let token = leaf.span().of(text);
        let angle = angles.contains(&leaf.span().start.at());
        let closes = matches!(token, ")" | "]") || (angle && token == ">");
        let marks = token == "!" && item.kind == MACRO_CALL;
        if gap && !said.is_empty() && !opened && !closes && !marks {
            said.push(' ');
        }
        gap = false;
        opened = matches!(token, "(" | "[") || (angle && token == "<");
        // A text over several lines is one token.
        said.push_str(&token.lines().map(str::trim).collect::<Vec<_>>().join(" "));
    }
    if said.ends_with(';') {
        said.pop();
        said.truncate(said.trim_end().len());
    }
    said
}
