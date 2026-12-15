//! Each way a manifest read by `toml` 0.8 could hand a row to a kind that
//! borrows its text, and one reader that borrows, as the control.

mod row;

use row::{Commit, Row};
use serde::Deserialize;

const FULL: &str = "0123456789abcdef0123456789abcdef01234567";

fn main() {
    let text = format!("rev = \"{FULL}\"\n");

    // 1. The deserializer over the text, which `toml::from_str` wraps.
    let de = toml::Deserializer::new(&text);
    match Row::deserialize(de) {
        Ok(r) => println!("1 toml::Deserializer: taken {:?}", r.rev),
        Err(e) => println!("1 toml::Deserializer: refused: {}", e.to_string().trim()),
    }

    // 2. The table held raw as a value, then deserialized from it.
    let value: toml::Value = toml::from_str(&text).expect("the text is TOML");
    match Row::deserialize(value.clone()) {
        Ok(r) => println!("2 toml::Value: taken {:?}", r.rev),
        Err(e) => println!("2 toml::Value: refused: {}", e.to_string().trim()),
    }

    // 3. The table held raw, each field read as text and parsed by the kind.
    let rev = value
        .get("rev")
        .and_then(toml::Value::as_str)
        .expect("rev is text");
    match Commit::parse(rev) {
        Ok(c) => println!("3 raw value, kind's parse: taken {c:?}"),
        Err(e) => println!("3 raw value, kind's parse: refused: {e}"),
    }
    // its failing control: a short rev is refused the same way
    let short: toml::Value = toml::from_str("rev = \"abc1234\"\n").expect("TOML");
    match Commit::parse(
        short
            .get("rev")
            .and_then(toml::Value::as_str)
            .expect("text"),
    ) {
        Ok(c) => println!("3 control, short rev: taken {c:?}"),
        Err(e) => println!("3 control, short rev: refused: {e}"),
    }

    // 4. Control: a reader that hands borrowed text takes the same row.
    let json = format!("{{\"rev\": \"{FULL}\"}}");
    match serde_json::from_str::<Row>(&json) {
        Ok(r) => println!("4 serde_json::from_str: taken {:?}", r.rev),
        Err(e) => println!("4 serde_json::from_str: refused: {e}"),
    }
}
