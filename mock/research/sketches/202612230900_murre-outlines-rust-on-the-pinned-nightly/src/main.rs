//! Whether murre's crates build under the pinned nightly, and whether what they publish makes an
//! outline of a file of Rust: each item's lines and its declaration. Each argument is a file.
//! `--tally` prints a line for each long file and the sums instead of the outlines.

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
    Outline,
    OutlineKind,
    Slot,
    Span,
    Stop,
    Text,
    Trivia,
    outline,
    read,
};
use murre_rust::kind::{ATTR, DOC_COMMENT};
use murre_rust::{Lexed, Rust, Short, lex, outline as kinds};

/// The kind `K`, an item's attributes counted to its docs, so that its declaration follows them.
struct Declared<K>(PhantomData<K>);

impl<K: OutlineKind<Lang = Rust>> OutlineKind for Declared<K> {
    type Lang = Rust;

    const BODY: Field = K::BODY;
    const DOCS: Field = Field::Across(&[DOC_COMMENT, ATTR]);
    const KIND: Kind = K::KIND;
    const NAME: Field = K::NAME;
}

struct Declarations;

impl Outline for Declarations {
    type Lang = Rust;

    const MARKS: &'static [Mark<Rust>] = &[
        Mark::of::<Declared<kinds::Fn>>(),
        Mark::of::<Declared<kinds::Struct>>(),
        Mark::of::<Declared<kinds::Union>>(),
        Mark::of::<Declared<kinds::Enum>>(),
        Mark::of::<Declared<kinds::Trait>>(),
        Mark::of::<Declared<kinds::Impl>>(),
        Mark::of::<Declared<kinds::TypeAlias>>(),
        Mark::of::<Declared<kinds::Const>>(),
        Mark::of::<Declared<kinds::Static>>(),
        Mark::of::<Declared<kinds::Module>>(),
        Mark::of::<Declared<kinds::ExternBlock>>(),
        Mark::of::<Declared<kinds::MacroRules>>(),
        Mark::of::<Declared<kinds::MacroDef>>(),
    ];
}

struct Declaration {
    first: usize,
    last:  usize,
    depth: usize,
    text:  String,
}

fn items(source: &str) -> Result<Vec<Declaration>, String> {
    let zero = count(0);
    let line = |at: usize| source[.. at].matches('\n').count() + 1;
    let text = Result::from(Text::new(source)).map_err(|e| format!("{e:?}"))?;
    let sizes: Result<Lexed, Short> = lex(text, &mut [][..], &mut [][..], &mut [][..]).into();
    let Err(short) = sizes else {
        return Err("a text with no lexeme".into());
    };
    let mut lexemes = vec![Lexeme::end(zero); short.lexemes.wanted];
    let blank = Trivia {
        tok:   EOF,
        len:   zero,
        flags: Flags::NONE,
    };
    let mut trivia = vec![blank; short.trivia.wanted];
    let cut = Cut {
        lexeme: zero,
        at:     zero,
    };
    let mut cuts = vec![cut; short.cuts.wanted];
    Result::from(lex(text, &mut lexemes[..], &mut trivia[..], &mut cuts[..]))
        .map_err(|e| format!("{e:?}"))?;
    let input =
        Result::from(Input::new(text, &lexemes, &trivia, &cuts)).map_err(|e| format!("{e:?}"))?;
    let fuel = Fuel(count(u32::MAX));
    let wanted = match Option::from(read::<Rust>(input, &mut [][..], fuel).stop) {
        Some(Stop::Full(e)) => e.wanted,
        stop => return Err(format!("stopped: {stop:?}")),
    };
    let mut slots = vec![Slot::EMPTY; wanted];
    let went = read::<Rust>(input, &mut slots[..], fuel);
    if let Some(stop) = Option::<Stop>::from(went.stop) {
        return Err(format!("stopped: {stop:?}"));
    }
    let tree = went.tree;
    if went.errors != zero {
        let bad = |s: &&Slot| s.is_missing().get() || (!s.is_leaf().get() && s.kind() == ERROR);
        let at = tree.slots().iter().find(bad);
        return Err(format!(
            "{} errors, the first on line {:?}",
            index(went.errors),
            at.map(|s| line(s.span().start.at()))
        ));
    }
    let mut open: Vec<Count> = vec![zero; tree.slots().len()];
    let mut lend = vec![Item::EMPTY; tree.slots().len()];
    let mut sink = Items::new(&mut lend[..]);
    Result::from(outline::<Declarations>(&tree, &mut open[..], &mut sink))
        .map_err(|e| format!("{e:?}"))?;
    let found = Result::from(sink.written()).map_err(|e| format!("{e:?}"))?;
    let leaves: Vec<Slot> = tree
        .slots()
        .iter()
        .copied()
        .filter(|s| s.is_leaf().get())
        .collect();
    let mut out = Vec::new();
    for item in found {
        let docs: Option<Span> = item.docs.into();
        let body: Option<Span> = item.body.into();
        let from = docs.map_or(item.span.start, |d| d.end).at();
        let to = body.map_or(item.span.end, |b| b.start).at();
        let first = leaves.partition_point(|s| s.span().start.at() < from);
        let (mut said, mut gap) = (String::new(), false);
        for leaf in &leaves[first ..] {
            if leaf.span().start.at() >= to {
                break;
            }
            if leaf.is_trivia().get() {
                gap = true;
                continue;
            }
            if gap && !said.is_empty() {
                said.push(' ');
            }
            gap = false;
            said.push_str(leaf.span().of(text));
        }
        out.push(Declaration {
            first: line(item.span.start.at()),
            last:  line(item.span.end.at()),
            depth: index(item.depth),
            text:  said,
        });
    }
    out.sort_by_key(|d| (d.first, d.depth));
    Ok(out)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let tally = args.first().is_some_and(|a| a == "--tally");
    let (mut taken, mut refused, mut long, mut over) = (0, 0, 0, 0);
    for path in args.iter().filter(|a| *a != "--tally") {
        let Ok(source) = std::fs::read_to_string(path) else {
            continue;
        };
        match items(&source) {
            Ok(found) => {
                taken += 1;
                let print: String = found
                    .iter()
                    .map(|d| {
                        let said: String = d.text.chars().take(100).collect();
                        format!("{}-{} {}{said}\n", d.first, d.last, "  ".repeat(d.depth))
                    })
                    .collect();
                if source.len() > 24_000 {
                    long += 1;
                    over += usize::from(print.len() > 12_000);
                    if tally {
                        println!("{} {} {} {path}", source.len(), print.len(), found.len());
                    }
                }
                if !tally {
                    println!("{path}\n{print}");
                }
            },
            Err(why) => {
                refused += 1;
                println!("refused {path}: {why}");
            },
        }
    }
    println!(
        "read {taken}, refused {refused}; over 24000 bytes {long}, of those with an outline over 12000 {over}"
    );
}
