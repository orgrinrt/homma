//! A printed line is built from names a row read made, numbers, flags, counts
//! and fixed words, and from no text. A `From` of a text, a `Default` and a
//! `Deserialize` would each make one out of any text. Each is refused with
//! E0277; the control is
//! `tests/compile_pass/a_row_read_gives_the_names_a_line_is_built_from.rs`.

use homma_org::surface_keys::Shown;

fn main() {
    let _from: Shown = "a held value".into();
    let _default: Shown = Default::default();
    let _read = toml::from_str::<Shown>("line = \"a held value\"\n");
}
