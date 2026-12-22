//! `toml::from_str` straight into a row that borrows: expected not to
//! compile, since the function asks for a type that owns what it reads.

mod row;

fn main() {
    let text = String::from("rev = \"0123456789abcdef0123456789abcdef01234567\"\n");
    let parsed: Result<row::Row, toml::de::Error> = toml::from_str(&text);
    println!("{}", parsed.is_ok());
}
