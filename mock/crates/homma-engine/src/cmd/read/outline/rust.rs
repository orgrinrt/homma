//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! Rust, read by murre, which nothing else here names.
//!
//! murre reads a text into a tree in memory its caller lends, and a lend too small says how much was
//! wanted, so each store is asked for once with none and then lent whole.

use std::marker::PhantomData;

use murre_core::count::{count, index};
use murre_core::{
    Count,
    Cut,
    EOF,
    ERROR,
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
use murre_rust::kind::{ATTR, DOC_COMMENT};
use murre_rust::{Lexed, Rust as Table, Short, lex, outline as kinds};

use super::{Declared, Lines, Outlined, Unread};

pub struct Rust;

impl Outlined for Rust {
    const ENDINGS: &'static [&'static str] = &[".rs"];
    const NAME: &'static str = "Rust";

    fn declared(text: &str) -> Result<Vec<Declared>, Unread> {
        let stores = Stores::of(text)?;
        let mut slots = Vec::new();
        let tree = stores.tree(&mut slots)?;
        declared(&tree, stores.text)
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

/// The items an outline has a line for.
struct Declarations;

impl Outline for Declarations {
    type Lang = Table;

    const MARKS: &'static [Mark<Table>] = &[
        Mark::of::<Of<kinds::Fn>>(),
        Mark::of::<Of<kinds::Struct>>(),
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
        let stop: Option<Stop> = read.stop.into();
        if stop.is_some() {
            return Err(why(stop));
        }
        if read.errors == NONE {
            return Ok(read.tree);
        }
        let first = read
            .tree
            .slots()
            .iter()
            .filter(|slot| slot.is_missing().get() || is_node(slot, ERROR))
            .map(|slot| slot.span().start.at())
            .min();
        Err(Unread::Error(
            first.map(|at| Newlines::of(self.text.str()).line(at)),
        ))
    }
}

fn why(stop: Option<Stop>) -> Unread {
    match stop {
        Some(Stop::TooDeep | Stop::Marks | Stop::Calls) => Unread::TooDeep,
        Some(Stop::Full(_) | Stop::Fuel | Stop::Halted) | None => Unread::TooMuch,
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
    let mut lent = vec![Item::EMPTY; slots.len()];
    let mut items = Items::new(&mut lent[..]);
    Result::from(outline::<Declarations>(tree, &mut open[..], &mut items))
        .map_err(|_| Unread::TooMuch)?;
    let items = Result::from(items.written()).map_err(|_| Unread::TooMuch)?;
    let leaves: Vec<Slot> = slots
        .iter()
        .copied()
        .filter(|slot| slot.is_leaf().get())
        .collect();
    let newlines = Newlines::of(text.str());
    // The outline gives an item before those inside it, and of two beside each other the later first.
    let mut items = items.to_vec();
    items.sort_by_key(|item| (item.span.start.at(), index(item.depth)));
    Ok(items
        .iter()
        .map(|item| {
            Declared {
                lines:       Lines {
                    first: newlines.line(item.span.start.at()),
                    last:  newlines.line(item.span.end.at()),
                },
                depth:       index(item.depth),
                declaration: declaration(item, &leaves, text),
            }
        })
        .collect())
}

/// What `item` is declared as: its tokens after its docs and attributes and before its body, with a space
/// where the text has one or a comment between two of them. A break of the line after an opening bracket
/// and before a closing one is none.
fn declaration(item: &Item, leaves: &[Slot], text: Text<'_>) -> String {
    let (docs, body): (Option<Span>, Option<Span>) = (item.docs.into(), item.body.into());
    let from = docs.map_or(item.span.start, |docs| docs.end).at();
    let to = body.map_or(item.span.end, |body| body.start).at();
    let start = |slot: &Slot| slot.span().start.at();
    let leaves = &leaves[leaves.partition_point(|leaf| start(leaf) < from) ..];
    let leaves = &leaves[.. leaves.partition_point(|leaf| start(leaf) < to)];
    let mut said = String::new();
    // What stands between the last token and the next.
    let mut gap = String::new();
    for leaf in leaves {
        let token = leaf.span().of(text);
        if leaf.is_trivia().get() {
            gap.push_str(token);
            continue;
        }
        let bracketed = said.ends_with(['(', '[', '<']) || token.starts_with([')', ']', '>']);
        if !gap.is_empty() && !said.is_empty() && !(gap.contains('\n') && bracketed) {
            said.push(' ');
        }
        gap.clear();
        // A text over several lines is one token.
        said.push_str(&token.lines().map(str::trim).collect::<Vec<_>>().join(" "));
    }
    if said.ends_with(';') {
        said.pop();
    }
    said
}
