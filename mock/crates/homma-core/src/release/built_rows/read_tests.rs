//! The loop that reads past a row with no `url`, over a walk and a writer of its own, so the
//! texts the loop is handed and the rows it is given are the ones each test says.

use std::cell::{Cell, RefCell};

use super::*;

fn fields(target: &str) -> Fields {
    Fields {
        target: target.to_owned(),
        rev:    "r".to_owned(),
        url:    "u".to_owned(),
        sha256: "s".to_owned(),
    }
}

#[test]
fn a_target_that_comes_back_with_no_url_after_being_given_one_is_refused() {
    // Mutation: a loop that gives the target an address again and goes on, whatever the walk says
    // of it, answers rows where this refuses, and walks four times.
    let walks = Cell::new(0);
    let gives = Cell::new(0);
    let walk = |_: &str| {
        walks.set(walks.get() + 1);
        Ok(if walks.get() <= 3 {
            Walked::NoUrl("x".to_owned())
        } else {
            Walked::Whole(vec![fields("x")])
        })
    };
    let give = |text: &str, _: &str| {
        gives.set(gives.get() + 1);
        Ok(text.to_owned())
    };
    let refused = read_with(String::new(), "built", walk, give).err();
    assert_eq!(
        refused.as_deref(),
        Some("built.x has no url, and the address given it did not mend that")
    );
    assert_eq!((walks.get(), gives.get()), (2, 1));
}

#[test]
fn each_target_with_no_url_is_given_one_once_and_the_walk_goes_on_over_the_text_it_was_given() {
    // The control of the one above: two different targets with no `url`, one after the other, are
    // each given an address, the walk is handed the text each gave, and the rows come out in the
    // walk's order with the targets that had no `url` told from the one that had.
    let seen = RefCell::new(Vec::new());
    let walk = |text: &str| {
        seen.borrow_mut().push(text.to_owned());
        Ok(match seen.borrow().len() {
            1 => Walked::NoUrl("x".to_owned()),
            2 => Walked::NoUrl("y".to_owned()),
            _ => Walked::Whole(vec![fields("x"), fields("y"), fields("z")]),
        })
    };
    let give = |text: &str, target: &str| Ok(format!("{text}{target}"));
    let rows = read_with("t".to_owned(), "built", walk, give).unwrap();
    let told: Vec<_> = rows
        .iter()
        .map(|(row, has_url)| (row.target.as_str(), *has_url))
        .collect();
    assert_eq!(told, [("x", false), ("y", false), ("z", true)]);
    assert_eq!(*seen.borrow(), ["t", "tx", "txy"]);
}

#[test]
fn a_walk_or_a_writer_that_refuses_ends_the_loop_with_its_line() {
    // Mutation: a refusal of the walk or of the writer swallowed, or the loop gone on over it.
    let refused = read_with(
        String::new(),
        "built",
        |_| Err("it is no document".to_owned()),
        |text, _| Ok(text.to_owned()),
    )
    .err();
    assert_eq!(refused.as_deref(), Some("it is no document"));
    let refused = read_with(
        String::new(),
        "built",
        |_| Ok(Walked::NoUrl("x".to_owned())),
        |_, _| Err("`x` could not be written".to_owned()),
    )
    .err();
    assert_eq!(refused.as_deref(), Some("`x` could not be written"));
}
