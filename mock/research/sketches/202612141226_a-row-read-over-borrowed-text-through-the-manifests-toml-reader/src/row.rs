//! A stand-in of a row kind written as the launcher library writes its own:
//! the text is borrowed, and its `Deserialize` asks `deserialize_str` and
//! answers only `visit_borrowed_str`. The shape is copied from that library's
//! `serde` feature, which no registry serves yet.

use core::fmt;

use serde::Deserialize;
use serde::de::{Deserializer, Error, Visitor};

/// A full commit: 40 lowercase hex digits, borrowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Commit<'a>(pub &'a str);

impl<'a> Commit<'a> {
    pub fn parse(text: &'a str) -> Result<Self, String> {
        let hex = text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a' ..= b'f').contains(&b));
        if text.len() == 40 && hex {
            Ok(Commit(text))
        } else {
            Err(format!("{text} is no full commit: 40 lowercase hex digits"))
        }
    }
}

impl<'de: 'a, 'a> Deserialize<'de> for Commit<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Read;
        impl<'de> Visitor<'de> for Read {
            type Value = Commit<'de>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a full commit")
            }

            fn visit_borrowed_str<E: Error>(self, text: &'de str) -> Result<Commit<'de>, E> {
                Commit::parse(text).map_err(E::custom)
            }
        }
        deserializer.deserialize_str(Read)
    }
}

/// One row, borrowing its field.
#[derive(Debug, Deserialize)]
pub struct Row<'a> {
    #[serde(borrow)]
    pub rev: Commit<'a>,
}
